package main

import (
	"context"
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/modelcontextprotocol/go-sdk/mcp"
)

type Item struct {
	ID          int64      `json:"id"`
	Name        string     `json:"name"`
	Description *string    `json:"description"`
	Category    *string    `json:"category" jsonschema:"comma-joined categories as stored, null when uncategorized"`
	Categories  []string   `json:"categories" jsonschema:"the individual categories"`
	Stock       *int32     `json:"stock" jsonschema:"units in stock, null when stock is not tracked"`
	HasImage    bool       `json:"has_image"`
	CreatedAt   *time.Time `json:"created_at"`
	UpdatedAt   *time.Time `json:"updated_at"`
}

type ItemList struct {
	Items []Item `json:"items"`
}

type listItemsInput struct {
	Category string `json:"category,omitempty" jsonschema:"only items that have exactly this category"`
	Name     string `json:"name,omitempty" jsonschema:"only items whose name contains this text (case-insensitive)"`
}

type itemIDInput struct {
	ID int64 `json:"id" jsonschema:"item id"`
}

type createItemInput struct {
	Name        string  `json:"name" jsonschema:"item name, 1-255 characters"`
	Description *string `json:"description,omitempty" jsonschema:"free text, up to 2000 characters"`
	Category    *string `json:"category,omitempty" jsonschema:"one or more categories separated by commas (',', '、' or '，'), up to 100 characters"`
	Stock       *int32  `json:"stock,omitempty" jsonschema:"units in stock, 0-1000000; omit to leave stock untracked"`
}

type updateItemInput struct {
	ID               int64   `json:"id" jsonschema:"item id"`
	Name             *string `json:"name,omitempty" jsonschema:"new name, 1-255 characters; omit to keep"`
	Description      *string `json:"description,omitempty" jsonschema:"new description, up to 2000 characters; omit to keep"`
	Category         *string `json:"category,omitempty" jsonschema:"new categories separated by commas, up to 100 characters; replaces all existing categories; omit to keep"`
	Stock            *int32  `json:"stock,omitempty" jsonschema:"new stock, 0-1000000; omit to keep"`
	ClearDescription bool    `json:"clear_description,omitempty" jsonschema:"true to remove the description"`
	ClearCategory    bool    `json:"clear_category,omitempty" jsonschema:"true to remove all categories"`
	ClearStock       bool    `json:"clear_stock,omitempty" jsonschema:"true to stop tracking stock (sets it to null)"`
}

const itemColumns = `id, name, description, category, stock, image_version IS NOT NULL, created_at, updated_at`

func (a *app) registerItemTools(s *mcp.Server) {
	mcp.AddTool(s, &mcp.Tool{Name: "list_items", Description: "List the user's items, newest first.", Annotations: readOnly}, a.listItems)
	mcp.AddTool(s, &mcp.Tool{Name: "get_item", Description: "Get one item.", Annotations: readOnly}, a.getItem)
	mcp.AddTool(s, &mcp.Tool{Name: "create_item", Description: "Create an item.", Annotations: additive}, a.createItem)
	mcp.AddTool(s, &mcp.Tool{Name: "update_item", Description: "Update an item. Omitted fields are kept; use the clear_* flags to remove a value.", Annotations: modifying}, a.updateItem)
	mcp.AddTool(s, &mcp.Tool{Name: "delete_item", Description: "Delete an item, its image, and its links to tasks (tasks that required it no longer do).", Annotations: destructive}, a.deleteItem)
}

func (a *app) listItems(ctx context.Context, _ *mcp.CallToolRequest, in listItemsInput) (*mcp.CallToolResult, ItemList, error) {
	rows, err := a.db.Query(ctx,
		`SELECT `+itemColumns+` FROM items
		 WHERE user_id = $1 AND strpos(lower(name), lower($2)) > 0
		 ORDER BY id DESC`,
		a.userID, strings.TrimSpace(in.Name))
	if err != nil {
		return nil, ItemList{}, err
	}
	items, err := pgx.CollectRows(rows, func(row pgx.CollectableRow) (Item, error) { return scanItem(row) })
	if err != nil {
		return nil, ItemList{}, err
	}
	// Filtered here rather than in SQL so older rows stored with other separators still match.
	if category := strings.TrimSpace(in.Category); category != "" {
		items = slices.DeleteFunc(items, func(item Item) bool { return !slices.Contains(item.Categories, category) })
	}
	return nil, ItemList{Items: items}, nil
}

func (a *app) getItem(ctx context.Context, _ *mcp.CallToolRequest, in itemIDInput) (*mcp.CallToolResult, Item, error) {
	item, err := findItem(ctx, a.db, a.userID, in.ID, false)
	return nil, item, err
}

func (a *app) createItem(ctx context.Context, _ *mcp.CallToolRequest, in createItemInput) (*mcp.CallToolResult, Item, error) {
	name, err := requiredText("name", in.Name, maxNameLength)
	if err != nil {
		return nil, Item{}, err
	}
	description, err := optionalText("description", in.Description, maxDescriptionLength)
	if err != nil {
		return nil, Item{}, err
	}
	category, err := categoryInput(in.Category)
	if err != nil {
		return nil, Item{}, err
	}
	if err := validStock(in.Stock); err != nil {
		return nil, Item{}, err
	}

	row := a.db.QueryRow(ctx,
		`INSERT INTO items (user_id, name, description, category, stock, created_at, updated_at)
		 VALUES ($1, $2, $3, $4, $5, now() AT TIME ZONE 'UTC', now() AT TIME ZONE 'UTC')
		 RETURNING `+itemColumns,
		a.userID, name, description, category, in.Stock)
	item, err := scanItem(row)
	return nil, item, err
}

func (a *app) updateItem(ctx context.Context, _ *mcp.CallToolRequest, in updateItemInput) (*mcp.CallToolResult, Item, error) {
	switch {
	case in.ClearDescription && in.Description != nil:
		return nil, Item{}, errors.New("clear_description cannot be combined with description")
	case in.ClearCategory && in.Category != nil:
		return nil, Item{}, errors.New("clear_category cannot be combined with category")
	case in.ClearStock && in.Stock != nil:
		return nil, Item{}, errors.New("clear_stock cannot be combined with stock")
	}

	var item Item
	err := pgx.BeginFunc(ctx, a.db, func(tx pgx.Tx) error {
		current, err := findItem(ctx, tx, a.userID, in.ID, true)
		if err != nil {
			return err
		}

		name, description, category, stock := current.Name, current.Description, current.Category, current.Stock
		if in.Name != nil {
			if name, err = requiredText("name", *in.Name, maxNameLength); err != nil {
				return err
			}
		}
		if in.Description != nil {
			if description, err = optionalText("description", in.Description, maxDescriptionLength); err != nil {
				return err
			}
		}
		if in.Category != nil {
			if category, err = categoryInput(in.Category); err != nil {
				return err
			}
		}
		if in.Stock != nil {
			if err := validStock(in.Stock); err != nil {
				return err
			}
			stock = in.Stock
		}
		if in.ClearDescription {
			description = nil
		}
		if in.ClearCategory {
			category = nil
		}
		if in.ClearStock {
			stock = nil
		}

		row := tx.QueryRow(ctx,
			`UPDATE items SET name = $3, description = $4, category = $5, stock = $6, updated_at = now() AT TIME ZONE 'UTC'
			 WHERE user_id = $1 AND id = $2
			 RETURNING `+itemColumns,
			a.userID, in.ID, name, description, category, stock)
		item, err = scanItem(row)
		return err
	})
	return nil, item, err
}

func (a *app) deleteItem(ctx context.Context, _ *mcp.CallToolRequest, in itemIDInput) (*mcp.CallToolResult, Deleted, error) {
	tag, err := a.db.Exec(ctx, `DELETE FROM items WHERE user_id = $1 AND id = $2`, a.userID, in.ID)
	if err != nil {
		return nil, Deleted{}, err
	}
	if tag.RowsAffected() == 0 {
		return nil, Deleted{}, fmt.Errorf("item %d not found", in.ID)
	}
	return nil, Deleted{ID: in.ID, Deleted: true}, nil
}

// categoryInput validates the raw text before normalizing, matching the web form's rule order.
func categoryInput(category *string) (*string, error) {
	raw, err := optionalText("category", category, maxCategoryLength)
	if err != nil || raw == nil {
		return nil, err
	}
	return normalizeCategory(*raw), nil
}

func findItem(ctx context.Context, q querier, userID, id int64, forUpdate bool) (Item, error) {
	sql := `SELECT ` + itemColumns + ` FROM items WHERE user_id = $1 AND id = $2`
	if forUpdate {
		sql += ` FOR UPDATE`
	}
	item, err := scanItem(q.QueryRow(ctx, sql, userID, id))
	if errors.Is(err, pgx.ErrNoRows) {
		return Item{}, fmt.Errorf("item %d not found", id)
	}
	return item, err
}

func scanItem(row pgx.Row) (Item, error) {
	var i Item
	err := row.Scan(&i.ID, &i.Name, &i.Description, &i.Category, &i.Stock, &i.HasImage, &i.CreatedAt, &i.UpdatedAt)
	i.Categories = categoriesOf(i.Category)
	return i, err
}

func categoriesOf(category *string) []string {
	if category == nil {
		return []string{}
	}
	normalized := normalizeCategory(*category)
	if normalized == nil {
		return []string{}
	}
	return strings.Split(*normalized, ",")
}
