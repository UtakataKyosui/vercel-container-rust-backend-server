# タスク・品物 MCP サーバー

AI（Claude Code などの MCP クライアント）から、このアプリのタスクと品物を読み書きするための MCP サーバーです。公式の Go SDK（[`github.com/modelcontextprotocol/go-sdk`](https://github.com/modelcontextprotocol/go-sdk)）で実装し、stdio で動きます。

Web アプリを経由せず、PostgreSQL に直接接続します。操作対象は `MCP_USER_EMAIL` で指定した 1 人のユーザーのデータだけです。ユーザー ID は起動時にメールアドレスから解決し、すべてのクエリをそのユーザーに絞り込みます。ツールの引数でユーザーを指定することはできません。

## ツール

| ツール | 内容 |
| --- | --- |
| `list_tasks` | タスク一覧（新しい順）。`completed` で完了状態を絞り込めます |
| `get_task` | タスク 1 件と、その先行タスク・必要な品物（数量・準備済みか・在庫） |
| `create_task` | タスクを作成。`starts_at` / `ends_at`（RFC 3339、オフセット付き）は両方指定するか両方省略します |
| `update_task` | タイトル・日時・完了状態を更新。省略した項目は変わりません。`clear_schedule: true` で日時を消します |
| `delete_task` | タスクを削除（先行タスク・必要な品物の紐付けも消えます） |
| `list_items` | 品物一覧（新しい順）。`category`（カテゴリの完全一致）と `name`（部分一致、大文字小文字を区別しない）で絞り込めます |
| `get_item` | 品物 1 件 |
| `create_item` | 品物を作成（`name`、任意で `description` / `category` / `stock`） |
| `update_item` | 品物を更新。省略した項目は変わりません。`clear_description` / `clear_category` / `clear_stock` で値を消します |
| `delete_item` | 品物を削除（画像とタスクへの紐付けも消えます） |

存在しない ID や他のユーザーの ID には `task 12 not found` / `item 34 not found` のエラーを返します。

入力の検証は Web アプリのフォームに合わせています。

- タスク: タイトルは必須・255 文字以内。開始・終了日時は両方そろえ、終了は開始より後にします。`update_task` では、指定した値と保存済みの値を合わせた結果を検証します。
- 品物: 名前は必須・255 文字以内、説明は 2000 文字以内、カテゴリは 100 文字以内、在庫は 0〜1,000,000。
- 文字列の前後の空白は取り除き、空になった任意項目は NULL として保存します。
- カテゴリは `,` `、` `，` で区切り、空要素と重複を除いて `,` でつないで保存します。
- 日時は UTC に変換して保存し、UTC で返します。

### 完了状態の変更

`update_task` の `completed` は、Web アプリの完了ボタンと同じ処理をします。

- `true`: 未完了の先行タスク、未準備の品物、在庫不足のいずれかがあれば拒否します。完了できた場合は、在庫を管理している品物の在庫を必要数だけ減らします。
- `false`: 未完了に戻し、減らした在庫を戻します。
- 在庫の増減は状態が実際に切り替わったときだけ行い、同じトランザクションで処理します。

## 環境変数

| 変数 | 内容 |
| --- | --- |
| `DATABASE_URL` | 必須。マイグレーション済みの PostgreSQL への接続文字列（例: `postgres://postgres@127.0.0.1/laravel`） |
| `MCP_USER_EMAIL` | 必須。操作対象ユーザーの `users.email`。見つからなければ起動時にエラーで終了します |

## ビルド

Go 1.25 以降が必要です。

```sh
cd mcp-server
go build -o mcp-server .
go test ./...
```

## Claude Code への登録

プロジェクトの `.mcp.json` に追加する例です。`command` にはビルドしたバイナリの絶対パスを指定します。

```json
{
  "mcpServers": {
    "task-items": {
      "type": "stdio",
      "command": "/path/to/repo/mcp-server/mcp-server",
      "env": {
        "DATABASE_URL": "postgres://postgres@127.0.0.1/laravel",
        "MCP_USER_EMAIL": "you@example.com"
      }
    }
  }
}
```

CLI で登録する場合:

```sh
claude mcp add task-items \
  --env DATABASE_URL=postgres://postgres@127.0.0.1/laravel \
  --env MCP_USER_EMAIL=you@example.com \
  -- /path/to/repo/mcp-server/mcp-server
```

`.mcp.json` に本番データベースの接続文字列を書く場合は、リポジトリにコミットしないでください。

## 制約

データベースを直接更新するため、Web アプリが行う次の処理は実行されません。

- **Google カレンダー**: カレンダーに登録済みのタスクのタイトルや日時を変更しても、イベントは更新されません。日時が残っていれば、Web アプリのタスク編集画面でカレンダー登録ボタンを押し直すと反映されます。`clear_schedule` で日時を消した場合は Web アプリから登録し直せないため、イベントは古いまま残ります。
- **Google ドライブ同期**: 品物の作成・更新や、完了による在庫の増減はドライブに同期されません。品物ページの「すべて同期」で、現在のデータベースの状態をドライブに反映できます。削除した品物の `item-<id>.json` / `item-<id>.jpg` は「すべて同期」でも消えないため、必要ならドライブで手動で削除してください。
- **品物の画像**: 画像の追加・削除はできません。`has_image` で画像の有無だけを返します。品物を削除すると画像も消えます。
- **先行タスク・必要な品物の紐付け**: 読み取り（`get_task`）だけで、追加・削除・準備済みの切り替えはできません。

削除について:

- Web アプリにはタスク・品物の削除機能がなく、削除はこのサーバーだけの機能です。
- `delete_task` は、Google カレンダーに登録済み（`calendar_registered: true`）のタスクを削除しません。削除するとカレンダーのイベントが残り、どのタスクにも結び付かなくなるためです。
- タスクを削除すると、そのタスクの先行タスク・必要な品物の紐付けと、他のタスクからそのタスクへの先行タスクの紐付けも消えます。
- 品物を削除すると、その品物を必要としていたすべてのタスクから紐付けが消えます。
