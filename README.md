<h1 align="center">Nextcloud Desktop 3 - Self-Hosted File Sync Client on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-0969da?style=flat" alt="Version 2026"></p>

<p align="center"><i>Nextcloud Desktop 3 - desktop sync client, selective sync, virtual files, Windows 10/11, self-hosted storage</i></p>

<p align="center"><img src="./assets/cover.png" alt="Nextcloud Desktop 3 on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Download Button</h2>

<p align="center">
  <a href="https://javierio03.github.io/nextcloud-desktop-3/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## The user

A freelance architectural visualiser who has run Nextcloud Desktop 3 for about two years, syncing render outputs and CAD source files between a home workstation, a shared studio server, and a notebook used on site visits.

## Opening question

> Q: How does Nextcloud Desktop 3 fit into your average working day?

The client runs from login and I mostly forget it. The Resources folder sits in the Windows Explorer sidebar, so saving a render straight into a synced folder is the whole workflow. Activity Review is where I look when something has changed while I was away from the desk.
​
## On the workflow

> Q: How do you start a new project with it?

I create the folder in the web interface first, which keeps the parent structure consistent across the studio server. Then in the desktop client's Folder Sync Connection dialog I add that path and point it at a local drive. Selective sync lets me untick the huge raw footage subfolder until I actually need it.
​
> Q: What happens mid-session when several files are moving at once?

Bandwidth settings are the thing I touch most. Background throttling keeps sync from eating the connection during a video call, and the sync icon in the system tray tells me quickly whether something is still uploading. If a cache folder starts syncing, I exclude it in the folder settings rather than waiting.
​
> Q: How do you wrap up and hand work off?

I move the deliverable into the Shared folder, wait for the green check in the tray, then share the link from the browser. Virtual files matter here: the studio keeps terabytes of past projects in the tree, but only files I open are actually downloaded to my laptop.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Selective sync | worth learning early |
| Virtual files | the real reason to upgrade |
| Conflict files | annoying but honest |
| Bandwidth limits | best kept at defaults |
| Activity Review | underrated in practice |

## Closing question

> Q: What would you tell someone starting with Nextcloud Desktop 3 today?
​
Set virtual files on during the first week and leave selective sync on. Getting the local folder tree right at the beginning saves months of moving a half-synced directory around later, and you stop worrying about disk space on thinner machines.

## Notes

Nextcloud is a trademark of Nextcloud GmbH. Nextcloud Desktop 3 is distributed by Nextcloud GmbH under open source licences. This page is an independent write-up and is not affiliated with or endorsed by the vendor.

<!-- m:a8a74e512a -->
