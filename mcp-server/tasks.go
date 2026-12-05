package main

import (
	"context"
	"errors"
	"fmt"
	"strings"
	"time"

	"github.com/jackc/pgx/v5"
	"github.com/modelcontextprotocol/go-sdk/mcp"
)

type Task struct {
	ID                 int64      `json:"id"`
	Title              string     `json:"title"`
	Completed          bool       `json:"completed"`
	StartsAt           *time.Time `json:"starts_at" jsonschema:"scheduled start (UTC), null when unscheduled"`
	EndsAt             *time.Time `json:"ends_at" jsonschema:"scheduled end (UTC), null when unscheduled"`
	CalendarRegistered bool       `json:"calendar_registered" jsonschema:"true when a Google Calendar event is linked; edits here do not update that event and the task cannot be deleted here"`
	CreatedAt          *time.Time `json:"created_at"`
	UpdatedAt          *time.Time `json:"updated_at"`
}

type Prerequisite struct {
	ID        int64  `json:"id"`
	Title     string `json:"title"`
	Completed bool   `json:"completed"`
}

type RequiredItem struct {
	ID       int64  `json:"id"`
	Name     string `json:"name"`
	Quantity int32  `json:"quantity" jsonschema:"how many units completing the task consumes"`
	Prepared bool   `json:"prepared"`
	Stock    *int32 `json:"stock" jsonschema:"current stock, null when the item is not tracked"`
}

type TaskDetail struct {
	Task
	Prerequisites []Prerequisite `json:"prerequisites" jsonschema:"tasks that must be completed first"`
	RequiredItems []RequiredItem `json:"required_items" jsonschema:"items the task needs"`
}

type TaskList struct {
	Tasks []Task `json:"tasks"`
}

type Deleted struct {
	ID      int64 `json:"id"`
	Deleted bool  `json:"deleted"`
}

type listTasksInput struct {
	Completed *bool `json:"completed,omitempty" jsonschema:"only return tasks with this completion state; omit for all tasks"`
}

type taskIDInput struct {
	ID int64 `json:"id" jsonschema:"task id"`
}

type createTaskInput struct {
	Title    string  `json:"title" jsonschema:"task title, 1-255 characters"`
	StartsAt *string `json:"starts_at,omitempty" jsonschema:"scheduled start, RFC 3339 with offset (e.g. 2026-12-10T09:00:00+09:00); must be given together with ends_at"`
	EndsAt   *string `json:"ends_at,omitempty" jsonschema:"scheduled end, RFC 3339 with offset; must be after starts_at"`
}

type updateTaskInput struct {
	ID            int64   `json:"id" jsonschema:"task id"`
	Title         *string `json:"title,omitempty" jsonschema:"new title, 1-255 characters; omit to keep"`
	StartsAt      *string `json:"starts_at,omitempty" jsonschema:"new scheduled start, RFC 3339 with offset; omit to keep. The resulting schedule must have both ends set or neither"`
	EndsAt        *string `json:"ends_at,omitempty" jsonschema:"new scheduled end, RFC 3339 with offset; omit to keep"`
	ClearSchedule bool    `json:"clear_schedule,omitempty" jsonschema:"true to remove both starts_at and ends_at; cannot be combined with them"`
	Completed     *bool   `json:"completed,omitempty" jsonschema:"true completes the task (refused while prerequisites are incomplete, required items are unprepared, or stock is short; consumes stock of tracked required items), false reopens it (restores that stock)"`
}

const taskColumns = `id, title, completed, starts_at, ends_at, google_event_id IS NOT NULL, created_at, updated_at`

func (a *app) registerTaskTools(s *mcp.Server) {
	mcp.AddTool(s, &mcp.Tool{Name: "list_tasks", Description: "List the user's tasks, newest first.", Annotations: readOnly}, a.listTasks)
	mcp.AddTool(s, &mcp.Tool{Name: "get_task", Description: "Get one task with its prerequisite tasks and required items.", Annotations: readOnly}, a.getTask)
	mcp.AddTool(s, &mcp.Tool{Name: "create_task", Description: "Create a task, optionally scheduled.", Annotations: additive}, a.createTask)
	mcp.AddTool(s, &mcp.Tool{Name: "update_task", Description: "Update a task's title, schedule, or completion. Omitted fields are kept. Does not update a linked Google Calendar event.", Annotations: modifying}, a.updateTask)
	mcp.AddTool(s, &mcp.Tool{Name: "delete_task", Description: "Delete a task and its prerequisite/item links. Refused for tasks registered in Google Calendar.", Annotations: destructive}, a.deleteTask)
}

func (a *app) listTasks(ctx context.Context, _ *mcp.CallToolRequest, in listTasksInput) (*mcp.CallToolResult, TaskList, error) {
	rows, err := a.db.Query(ctx,
		`SELECT `+taskColumns+` FROM tasks WHERE user_id = $1 AND ($2::boolean IS NULL OR completed = $2) ORDER BY id DESC`,
		a.userID, in.Completed)
	if err != nil {
		return nil, TaskList{}, err
	}
	tasks, err := pgx.CollectRows(rows, func(row pgx.CollectableRow) (Task, error) { return scanTask(row) })
	if err != nil {
		return nil, TaskList{}, err
	}
	return nil, TaskList{Tasks: tasks}, nil
}

func (a *app) getTask(ctx context.Context, _ *mcp.CallToolRequest, in taskIDInput) (*mcp.CallToolResult, TaskDetail, error) {
	task, err := findTask(ctx, a.db, a.userID, in.ID, false)
	if err != nil {
		return nil, TaskDetail{}, err
	}
	detail := TaskDetail{Task: task}
	if detail.Prerequisites, err = prerequisitesOf(ctx, a.db, a.userID, task.ID); err != nil {
		return nil, TaskDetail{}, err
	}
	if detail.RequiredItems, err = requiredItemsOf(ctx, a.db, a.userID, task.ID); err != nil {
		return nil, TaskDetail{}, err
	}
	return nil, detail, nil
}

func (a *app) createTask(ctx context.Context, _ *mcp.CallToolRequest, in createTaskInput) (*mcp.CallToolResult, Task, error) {
	title, err := requiredText("title", in.Title, maxTitleLength)
	if err != nil {
		return nil, Task{}, err
	}
	startsAt, endsAt, err := parseSchedule(in.StartsAt, in.EndsAt)
	if err != nil {
		return nil, Task{}, err
	}
	if err := validSchedule(startsAt, endsAt); err != nil {
		return nil, Task{}, err
	}

	row := a.db.QueryRow(ctx,
		`INSERT INTO tasks (user_id, title, completed, starts_at, ends_at, created_at, updated_at)
		 VALUES ($1, $2, false, $3, $4, now() AT TIME ZONE 'UTC', now() AT TIME ZONE 'UTC')
		 RETURNING `+taskColumns,
		a.userID, title, startsAt, endsAt)
	task, err := scanTask(row)
	return nil, task, err
}

func (a *app) updateTask(ctx context.Context, _ *mcp.CallToolRequest, in updateTaskInput) (*mcp.CallToolResult, Task, error) {
	if in.ClearSchedule && (in.StartsAt != nil || in.EndsAt != nil) {
		return nil, Task{}, errors.New("clear_schedule cannot be combined with starts_at or ends_at")
	}

	var task Task
	err := pgx.BeginFunc(ctx, a.db, func(tx pgx.Tx) error {
		current, err := findTask(ctx, tx, a.userID, in.ID, true)
		if err != nil {
			return err
		}

		title := current.Title
		if in.Title != nil {
			if title, err = requiredText("title", *in.Title, maxTitleLength); err != nil {
				return err
			}
		}
		startsAt, endsAt := current.StartsAt, current.EndsAt
		if in.ClearSchedule {
			startsAt, endsAt = nil, nil
		}
		if in.StartsAt != nil {
			if startsAt, err = parseTime("starts_at", in.StartsAt); err != nil {
				return err
			}
		}
		if in.EndsAt != nil {
			if endsAt, err = parseTime("ends_at", in.EndsAt); err != nil {
				return err
			}
		}
		if err := validSchedule(startsAt, endsAt); err != nil {
			return err
		}

		if in.Completed != nil && *in.Completed != current.Completed {
			if err := setCompleted(ctx, tx, a.userID, current, *in.Completed); err != nil {
				return err
			}
		}

		row := tx.QueryRow(ctx,
			`UPDATE tasks SET title = $3, starts_at = $4, ends_at = $5, updated_at = now() AT TIME ZONE 'UTC'
			 WHERE user_id = $1 AND id = $2
			 RETURNING `+taskColumns,
			a.userID, in.ID, title, startsAt, endsAt)
		task, err = scanTask(row)
		return err
	})
	return nil, task, err
}

func (a *app) deleteTask(ctx context.Context, _ *mcp.CallToolRequest, in taskIDInput) (*mcp.CallToolResult, Deleted, error) {
	tag, err := a.db.Exec(ctx,
		`DELETE FROM tasks WHERE user_id = $1 AND id = $2 AND google_event_id IS NULL`, a.userID, in.ID)
	if err != nil {
		return nil, Deleted{}, err
	}
	if tag.RowsAffected() == 0 {
		if _, err := findTask(ctx, a.db, a.userID, in.ID, false); err != nil {
			return nil, Deleted{}, err
		}
		return nil, Deleted{}, fmt.Errorf("task %d is registered in Google Calendar; deleting it here would leave its calendar event orphaned, so deletion is refused", in.ID)
	}
	return nil, Deleted{ID: in.ID, Deleted: true}, nil
}

// setCompleted mirrors the web app's task completion handler, including its stock bookkeeping.
func setCompleted(ctx context.Context, tx pgx.Tx, userID int64, task Task, completed bool) error {
	if completed {
		if reason, err := blockedReason(ctx, tx, userID, task.ID); err != nil {
			return err
		} else if reason != "" {
			return fmt.Errorf("task %d cannot be completed: %s", task.ID, reason)
		}
	}

	tag, err := tx.Exec(ctx,
		`UPDATE tasks SET completed = $3 WHERE user_id = $1 AND id = $2 AND completed = NOT $3`,
		userID, task.ID, completed)
	if err != nil || tag.RowsAffected() != 1 {
		return err
	}

	// Ordered by item so concurrent completions lock item rows in the same order.
	rows, err := tx.Query(ctx, `SELECT item_id, quantity FROM task_items WHERE task_id = $1 ORDER BY item_id`, task.ID)
	if err != nil {
		return err
	}
	type link struct{ itemID, quantity int64 }
	links, err := pgx.CollectRows(rows, func(row pgx.CollectableRow) (link, error) {
		var l link
		return l, row.Scan(&l.itemID, &l.quantity)
	})
	if err != nil {
		return err
	}

	for _, l := range links {
		if !completed {
			if _, err := tx.Exec(ctx,
				`UPDATE items SET stock = stock + $3 WHERE user_id = $1 AND id = $2 AND stock IS NOT NULL`,
				userID, l.itemID, l.quantity); err != nil {
				return err
			}
			continue
		}
		tag, err := tx.Exec(ctx,
			`UPDATE items SET stock = stock - $3 WHERE user_id = $1 AND id = $2 AND stock >= $3`,
			userID, l.itemID, l.quantity)
		if err != nil {
			return err
		}
		if tag.RowsAffected() == 0 {
			var name string
			var stock *int32
			err := tx.QueryRow(ctx, `SELECT name, stock FROM items WHERE user_id = $1 AND id = $2`, userID, l.itemID).Scan(&name, &stock)
			if err != nil && !errors.Is(err, pgx.ErrNoRows) {
				return err
			}
			if err != nil || stock != nil {
				return fmt.Errorf("task %d cannot be completed: stock ran short for item %d", task.ID, l.itemID)
			}
		}
	}
	return nil
}

func blockedReason(ctx context.Context, q querier, userID, taskID int64) (string, error) {
	prerequisites, err := prerequisitesOf(ctx, q, userID, taskID)
	if err != nil {
		return "", err
	}
	items, err := requiredItemsOf(ctx, q, userID, taskID)
	if err != nil {
		return "", err
	}

	var incomplete, unprepared, short []string
	for _, p := range prerequisites {
		if !p.Completed {
			incomplete = append(incomplete, fmt.Sprintf("%q (task %d)", p.Title, p.ID))
		}
	}
	for _, item := range items {
		if !item.Prepared {
			unprepared = append(unprepared, fmt.Sprintf("%q (item %d)", item.Name, item.ID))
		}
		if item.Stock != nil && *item.Stock < item.Quantity {
			short = append(short, fmt.Sprintf("%q (item %d, need %d, have %d)", item.Name, item.ID, item.Quantity, *item.Stock))
		}
	}

	var reasons []string
	if len(incomplete) > 0 {
		reasons = append(reasons, "incomplete prerequisites: "+strings.Join(incomplete, ", "))
	}
	if len(unprepared) > 0 {
		reasons = append(reasons, "unprepared items: "+strings.Join(unprepared, ", "))
	}
	if len(short) > 0 {
		reasons = append(reasons, "short stock: "+strings.Join(short, ", "))
	}
	return strings.Join(reasons, "; "), nil
}

type querier interface {
	Query(ctx context.Context, sql string, args ...any) (pgx.Rows, error)
	QueryRow(ctx context.Context, sql string, args ...any) pgx.Row
}

func findTask(ctx context.Context, q querier, userID, id int64, forUpdate bool) (Task, error) {
	sql := `SELECT ` + taskColumns + ` FROM tasks WHERE user_id = $1 AND id = $2`
	if forUpdate {
		sql += ` FOR UPDATE`
	}
	task, err := scanTask(q.QueryRow(ctx, sql, userID, id))
	if errors.Is(err, pgx.ErrNoRows) {
		return Task{}, fmt.Errorf("task %d not found", id)
	}
	return task, err
}

func scanTask(row pgx.Row) (Task, error) {
	var t Task
	err := row.Scan(&t.ID, &t.Title, &t.Completed, &t.StartsAt, &t.EndsAt, &t.CalendarRegistered, &t.CreatedAt, &t.UpdatedAt)
	return t, err
}

func prerequisitesOf(ctx context.Context, q querier, userID, taskID int64) ([]Prerequisite, error) {
	rows, err := q.Query(ctx,
		`SELECT t.id, t.title, t.completed FROM task_prerequisites p
		 JOIN tasks t ON t.id = p.prerequisite_id
		 WHERE p.task_id = $1 AND t.user_id = $2 ORDER BY t.id`,
		taskID, userID)
	if err != nil {
		return nil, err
	}
	return pgx.CollectRows(rows, pgx.RowToStructByPos[Prerequisite])
}

func requiredItemsOf(ctx context.Context, q querier, userID, taskID int64) ([]RequiredItem, error) {
	rows, err := q.Query(ctx,
		`SELECT i.id, i.name, ti.quantity, ti.prepared, i.stock FROM task_items ti
		 JOIN items i ON i.id = ti.item_id
		 WHERE ti.task_id = $1 AND i.user_id = $2 ORDER BY i.id`,
		taskID, userID)
	if err != nil {
		return nil, err
	}
	return pgx.CollectRows(rows, pgx.RowToStructByPos[RequiredItem])
}

func parseSchedule(startsAt, endsAt *string) (*time.Time, *time.Time, error) {
	start, err := parseTime("starts_at", startsAt)
	if err != nil {
		return nil, nil, err
	}
	end, err := parseTime("ends_at", endsAt)
	return start, end, err
}
