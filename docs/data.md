# Data tools

[Relay](../README.md) · [Workspace](workspace.md) · [Shortcuts](shortcuts.md) · [Git](git.md)

Press **⌘8** to open Data, then click **+** or press **⌃Return** to add a source. Relay remembers connections per project. Removing a connection leaves the database or bucket intact.

| Source | What you need |
| --- | --- |
| [SQLite](#sqlite) | An existing database file or a location for a new one |
| [PostgreSQL](#postgresql) | `psql` with CSV support and a database account |
| [S3](#s3-and-compatible-storage) | AWS CLI v2 and credentials for the bucket |

Click the chevron beside the active source to hide or show its tables, schemas, or folders. Collapsing the source keeps your current view open.

## Browse tables and run queries

Click a SQLite or PostgreSQL table or view to open a read-only grid. To write SQL, right-click the database in Data and choose **Open Query Console**. The terminal icon in Data opens the active database’s console. Browsing tables on the same connection keeps your SQL draft and last results.

Press **⌘E** to reopen a table or view you’ve browsed in this project. Search by table, schema, or database name and press **Return** to open it on its original connection. Removing a connection also removes its tables from recent results.

Press **⌘F** in the grid or click **Filter rows** to search the whole table. Click **All columns** to narrow the search to one column. Relay treats the text literally, including `%` and `_`. Filtering starts at the first page. Clear the field to see all rows.

Use the arrows below the grid to move between pages or return to the first row. The page size menu offers 25, 50, 100 or 200 rows. Refresh reloads the current page. Rows can move between pages if the database changes.

Pause over a column header to see its data type. A key icon marks primary keys and a chain link marks foreign keys. A column can show both. SQLite query results retain these icons for columns with a known source. PostgreSQL reports keys in the table browser.

For SQLite expressions without a declared type, Relay uses the non-null values in the result and shows **Mixed** if their types differ.

Pause over a cell in a table or query result to reveal the copy icon. If the value doesn’t fit, a preview appears at the same time. Move the pointer into the preview to scroll through long values. Click the copy icon to copy the cell, or click elsewhere in the row to copy the whole row as tab-separated text.

## SQLite

Choose **Connect SQLite** to open a file, or create a new database from **+**. Try this query on any SQLite database to list its tables and views.

```sql
SELECT type, name
FROM sqlite_schema
WHERE type IN ('table', 'view')
ORDER BY name;
```

Press **⌘Return** to run one statement at a time. Connections start read-only. Click **Read-only** to enable writes. Successful writes commit immediately.

![Relay showing the departures table, row filter and page controls in a sample SQLite database](screenshots/sqlite.png)

## PostgreSQL

Enter the host, port, user, database, and SSL mode. **Test connection** leaves saved credentials unchanged. **Save connection** checks the connection and stores any password you enter in macOS Keychain. After upgrading from a version that kept passwords in memory, edit each connection and save its password once.

- On a new connection, leave the password blank for libpq authentication such as `~/.pgpass`.
- On a connection with a saved password, leave the field blank to keep it or enter a replacement. Re-enter it if you change the host, port, user, or SSL mode.
- To switch to libpq authentication, click **Clear password**, then **Save connection**. Relay removes the Keychain item after a successful save. Removing a connection also removes its saved password.

Expand a schema and click a table to browse its rows. The **Columns** icon at the end of the row shows the definition. Refresh the tree after changing the schema.

Each run starts a new `psql` process with a 30-second statement timeout. Use a database role with read-only privileges when access must be restricted. SQL can override the read-only transaction default. Keep secrets out of queries and filters because Relay passes SQL to `psql` as a command argument.

## Query console results

For both databases, the grid displays up to 500 rows and 2,048 characters per text cell. For PostgreSQL, Relay keeps up to 8 MiB of CSV for the preview and displays only complete rows. It drains the remaining output and waits for `psql` to finish before reporting success. Use `LIMIT` and select fewer columns to reduce work in PostgreSQL and `psql`, especially for large fields.

## S3 and compatible storage

1. Enter a bucket, region, and optional prefix. Include a trailing slash for folders.
2. Enter the name of a locally configured AWS profile or leave it blank to use the default CLI credential chain. Leave the endpoint blank for AWS or enter your provider's endpoint URL.
3. Open the bucket. Navigate with the folder tree or up arrow. Relay requests 500 keys at a time.
4. Click the copy icon for an S3 URI or the object row to download it to a new file.

The upload button sends one file to the current prefix after confirmation. Check the destination carefully because an upload can replace an object of the same name.
