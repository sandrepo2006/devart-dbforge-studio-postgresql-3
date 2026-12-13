<h1 align="center">Devart Dbforge Studio Postgresql 3 - PostgreSQL IDE and PL/pgSQL Debugger on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6366f1?style=flat" alt="Version 2026"></p>

<p align="center"><i>Devart Dbforge Studio Postgresql 3 - PostgreSQL IDE, visual query builder, PL/pgSQL debugger, schema designer</i></p>
​
<p align="center"><img src="./assets/cover.png" alt="Devart Dbforge Studio Postgresql 3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Windows Install Guide</h2>
​
<p align="center">
  <a href="https://sandrepo2006.github.io/devart-dbforge-studio-postgresql-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* A Windows IDE for PostgreSQL development with a visual query builder and a PL/pgSQL debugger built in.
* Connect to a server, browse schema objects, and open a SQL editor to run queries.
* After you press Execute, results land in a grid and the debugger steps through your function line by line.

## First 3 clicks

1. Click **Database > New Connection**, enter host, port, database, and credentials, then click **Test Connection**.
2. In Database Explorer, expand the **Schemas** node and double-click a table to open its data editor.
3. Click **New SQL** on the toolbar, type a query, and press **F5** to run it against the active connection.
​
## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New SQL document |
| Ctrl+O | Open SQL script |
| Ctrl+S | Save current script |
| Ctrl+F | Find in editor |
| Ctrl+Shift+F | Find in database objects |
| F5 | Execute query |
| Ctrl+Shift+E | Execute as script |
| F9 | Toggle breakpoint in PL/pgSQL |
| F10 | Step over during debugging |
| F11 | Step into during debugging |

## Next steps

* **Visual query builder** - Drag tables onto the Query Builder canvas to compose joins without typing SQL.
* **Debugging session** - Compile a function, set a breakpoint with F9, and walk through it with F10 and F11.
* **Schema comparison** - Compare two databases or scripts and generate a sync script from the diff.

## FAQ

### How do I switch the active connection for a query tab?
Use the connection dropdown in the SQL editor toolbar, or right-click a connection in Database Explorer and choose Set as Active.

### Where does the PL/pgSQL debugger get its breakpoints?
Breakpoints are stored per database session, so they persist while the debug session is open and are set by clicking the gutter or pressing F9 on a line.

### Can I compare a live database against a SQL script?
Yes. Open Schema Comparison, pick the database as source and the script as target, then run the comparison to see the diff.
​
## Notes

DbForge Studio for PostgreSQL is a commercial product of Devart. PostgreSQL is a trademark of the PostgreSQL Community Association of Canada. Windows is a trademark of Microsoft Corporation.

<!-- m:a988c7bd43 -->

