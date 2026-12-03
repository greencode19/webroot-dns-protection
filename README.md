<h1 align="center">Webroot DNS Protection - Cloud DNS Filtering for Windows 10/11</h1>

<p align="center"><i>A cloud-hosted DNS filtering service from Webroot that blocks malicious domains, intercepts phishing sites, and enforces content categories before a connection is ever made. It is aimed at home users and small businesses that want network-level protection without running a full security suite on every machine.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-8957e5?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Webroot DNS Protection on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://greencode19.github.io/webroot-dns-protection/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Webroot DNS Protection

Webroot DNS Protection is a cloud DNS filtering service, meaning it resolves domain lookups through Webroot's own servers and refuses to answer for domains known to be malicious, phishing, or outside the categories you have allowed. Unlike browser extensions that only protect a single application, or a traditional antivirus that inspects files after they land, this service filters at the name resolution layer so bad destinations are blocked before any content is downloaded. It comes from Webroot, a long-established security vendor now part of the OpenText family.

The service was built for Windows 10 and 11 machines on home or small office networks where managing a firewall by hand is impractical. On a typical PC it runs as a lightweight system service that redirects DNS queries to Webroot's resolvers and applies the policy attached to that device. It sits alongside antivirus, browser, and backup tools without interfering with them, since it only handles name lookups and leaves file inspection and application behavior to whatever else you already run.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit, version 1809) | Windows 11 (23H2 or later) |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 4 GB or more |
| Network | Always-on internet connection | Wired or stable Wi-Fi with low latency |
| Storage | 100 MB free disk space | 250 MB free disk space |
| Account | Active Webroot DNS Protection subscription | Subscription with per-device policy assigned |

## What It Does

* Routes every DNS lookup from the machine through Webroot's cloud resolvers instead of the network's default DNS servers.
* Blocks resolution of domains classified as malicious, phishing, or command-and-control infrastructure.
* Applies content category filters such as gambling, adult content, or social media according to the policy set for the device.
* Logs blocked and allowed lookups so an administrator can review what the machine tried to reach.
* Syncs policy changes from the Webroot management console to the local agent without requiring a reboot.
* Restores normal DNS settings automatically if the local agent is uninstalled or loses its cloud connection.

## Why It's Useful

Consider what happens when someone on your network clicks a link in a phishing email. Without filtering, the browser resolves the domain, loads the page, and the fake login form is already on screen before antivirus has a chance to react. With DNS filtering in place, that lookup fails, the browser shows a block page, and the credential theft never gets a chance to start. The same applies to malvertising redirects and drive-by downloads that depend on resolving a known-bad hostname.

On a home network with kids, or a small office with a shared connection, content categories are the practical part. You can block gambling or adult sites across every Windows machine on the plan without touching each browser's settings, and you can change the policy centrally when something needs adjusting. It is a single control point instead of a pile of per-app configurations.

There is also a quieter benefit: DNS filtering catches a class of threat that file-based antivirus often misses, because the malicious payload may be brand new or may never be written to disk at all. Blocking at the name resolution stage removes the delivery channel rather than chasing the payload, and it does so with almost no CPU cost on the endpoint.

## Getting Started

1. Download the Webroot DNS Protection installer from the Webroot portal and run it on the Windows 10 or 11 machine you want to protect.
2. Sign in with the Webroot account that holds your subscription, or enter the activation code provided by your administrator.
3. When prompted, choose whether this device should use the default policy or a specific policy already defined in the Webroot console.
4. Open the tray icon and confirm the status reads Protected, which means lookups are now going through Webroot's resolvers.
5. Visit a known test domain such as Webroot's own block test page to confirm the block response appears in the browser and in the local log.

## Common Tasks

**Block a category on a child's laptop.** Open the Webroot management console, select the device, and assign a policy with the categories you want filtered. The local agent picks up the change within a minute and the next lookup for a blocked site fails.

**Add an exception for a work site.** In the console, open the policy in use, go to the allow list, and add the domain the business needs. Save the policy and the device will resolve that domain normally again.

**Review what was blocked last week.** Open the console's reporting view, filter by device and date range, and export the log if you need to share it. Each entry shows the queried domain, the category, and whether the lookup was allowed or blocked.

**Temporarily pause filtering for a troubleshooting session.** Right-click the tray icon and choose Pause Protection, then select a duration. Filtering resumes automatically when the timer expires, so you cannot forget to turn it back on.

## FAQ

### Does Webroot DNS Protection change my IP address or route my traffic through a VPN?
No. It only redirects DNS lookups to Webroot's resolvers. Your traffic still travels over your normal internet connection, and your public IP address is unchanged.

### Will it conflict with my existing antivirus or firewall?
In normal use it coexists with third-party antivirus and Windows Defender Firewall, because it operates at the DNS layer rather than intercepting files or packets. If another product also rewrites DNS settings, check which one wins after installation.

### What happens if the cloud service is unreachable?
The local agent falls back to a fail-open or fail-closed mode depending on your policy setting, and either restores the previous DNS configuration or keeps blocking with a cached policy. The tray icon shows the connection state so you can tell which mode is active.

### Can I use one subscription across several Windows PCs?
Yes, most Webroot DNS Protection plans cover multiple devices under a single account, and each device can be assigned its own policy from the console. The exact device count depends on the plan you purchased.

## Notes

Webroot and Webroot DNS Protection are trademarks of Webroot, Inc., an OpenText company. Windows 10 and Windows 11 are trademarks of Microsoft Corporation. Feature availability and interface layout may differ between subscription tiers and product versions.