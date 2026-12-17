# Project files

Put the **NodeEye repository** directly inside `nodeeye/`. You can copy your existing folder contents or clone into this empty directory. Keep the project’s original layout.

The portfolio reads only [catalog.json](catalog.json) when the Rust server starts. It never scans project folders or runs their code. Git ignores everything here except this guide and the catalog. The **GitHub** icon links to your profile.

To feature another project, create a sibling folder and add a catalog entry with its `id`, `name`, `label` and `description`. Use a unique lowercase folder name with letters, digits and hyphens as its ID. The list order sets the display order. Only `nodeeye` has a custom demo.

After changing the catalog, run these commands from the portfolio directory.

```powershell
.\scripts\stop-local.ps1
.\scripts\start-local.ps1
```

Changes to the source inside `nodeeye/` need no portfolio restart. Keep credentials and private details out of the catalog.
