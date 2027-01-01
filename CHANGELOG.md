# Changelog

## [1.5.1](https://github.com/404Simon/hytte/compare/v1.5.0...v1.5.1) (2027-01-01)


### Bug Fixes

* **cli:** update zbus past a deadlock ([408c31a](https://github.com/404Simon/hytte/commit/408c31aa4135995829d8acf5de96723283ad8fa2))
* **desktop:** encode font checksums for sha2 0.11 ([2ae0f3f](https://github.com/404Simon/hytte/commit/2ae0f3f67227430e086123bdbeadd6fd1582c6f9))
* **desktop:** reopen Up next after the agenda ([e4ec9f0](https://github.com/404Simon/hytte/commit/e4ec9f018ceb2449694112a4b86a549a21b4e1f6))
* mark the selected day in the small month ([21736ff](https://github.com/404Simon/hytte/commit/21736ffeb3bde12d6a73d70eaac59dedae68be83))
* open a clicked day in the narrow month ([8d26f66](https://github.com/404Simon/hytte/commit/8d26f662a687427c596d6479e083795f6688ab62))

## [1.5.0](https://github.com/404Simon/hytte/compare/v1.4.0...v1.5.0) (2026-12-31)


### Features

* add a Grafana dashboard and test stack ([13dee76](https://github.com/404Simon/hytte/commit/13dee761fab0410dd6341c007733be6f0589c2da))
* **android:** show one calendar with a double tap ([b0557f2](https://github.com/404Simon/hytte/commit/b0557f29ba3b826b2ea48757bb9d8d2356918516))
* count events that Hytte cannot read ([4341bad](https://github.com/404Simon/hytte/commit/4341badda2a024b412f2f4fef5975a8c8e8ec5d8))
* **desktop:** install released builds with Nix ([877a2f4](https://github.com/404Simon/hytte/commit/877a2f45f32055c6d99dfc397539dd5d1e3aeb0c))
* **desktop:** toggle the sidebar and agenda ([7a57fb1](https://github.com/404Simon/hytte/commit/7a57fb1cb4e7cd2e6fbff5d522a99e9b0fb37122))
* **server:** export Prometheus metrics ([d4dcc1f](https://github.com/404Simon/hytte/commit/d4dcc1f0b97bfda126dbb9e75712c44e2d7f798f))
* **web:** toggle the sidebar and agenda ([9e0bbb9](https://github.com/404Simon/hytte/commit/9e0bbb913b507ea71db152436d5e9f6208053333))


### Bug Fixes

* **android:** keep normal swipes from snapping back ([7ae238b](https://github.com/404Simon/hytte/commit/7ae238b1f85cc7a989f251c1f7e1ac100df37b1a))
* **desktop:** open the file dialog for imports ([4b73fae](https://github.com/404Simon/hytte/commit/4b73fae39f24f74792963edc7d7ea0153e72384f))
* say when a calendar is too large ([747de48](https://github.com/404Simon/hytte/commit/747de48fd4e4cd3fe5336ea820de2f2ca91e28ec))
* say when the server disk is full ([96609eb](https://github.com/404Simon/hytte/commit/96609eb8285f55bfb95567bef2fc3de8361804ef))
* **web:** keep the focus when a dialog opens slowly ([e6b96f3](https://github.com/404Simon/hytte/commit/e6b96f3cbd894f16b771a1584920155093dccade))
* **web:** load a new person's events first ([4241e2c](https://github.com/404Simon/hytte/commit/4241e2cf74f0e4eac92ad6063b3bc59b7e06d446))


### Performance Improvements

* **core:** stop counting after the last date ([f6dd196](https://github.com/404Simon/hytte/commit/f6dd196ed8ecb7640604cfc346a4e8260d2de801))
* **server:** read a calendar before locking ([177dedb](https://github.com/404Simon/hytte/commit/177dedb3d426c9c3dfaa52909f05fc0a5995f869))

## [1.4.0](https://github.com/404Simon/hytte/compare/v1.3.0...v1.4.0) (2026-12-30)


### Features

* **android:** animate the agenda and view switch ([9d5a3a5](https://github.com/404Simon/hytte/commit/9d5a3a563ca00f00c131a95d550115123ff87f8b))
* **android:** blend the banner between months ([014f4f2](https://github.com/404Simon/hytte/commit/014f4f28dce9832ac15306574996074c0298a0d2))
* **android:** import events from other apps ([60df570](https://github.com/404Simon/hytte/commit/60df570ccde584fe03b53508b64e05b9c7905bdb))
* **android:** move events with the month swipe ([4621335](https://github.com/404Simon/hytte/commit/46213350a43d7ca291721747480321d3a9976c2a))
* **android:** open calendar files from the form ([452c065](https://github.com/404Simon/hytte/commit/452c06568669534ad16b2be8581cb7460412c5de))
* **client:** draft events from calendar files ([7efe3ca](https://github.com/404Simon/hytte/commit/7efe3ca31249c1401b90827d06d609e05154e50d))
* **desktop:** import calendar files ([25eaa94](https://github.com/404Simon/hytte/commit/25eaa949df8ee1a024a014f5281d5feb54cacc24))
* **web:** import calendar files ([e24b9cd](https://github.com/404Simon/hytte/commit/e24b9cd64ab17d273b4180cd7a0cc810ed0a4761))


### Bug Fixes

* **android:** settle the pager after a resize ([d0f8fb0](https://github.com/404Simon/hytte/commit/d0f8fb0fdb17a161cf848577b22ca6b5efec8cae))
* **docker:** make trusted proxies configurable ([3112048](https://github.com/404Simon/hytte/commit/3112048e21ca22c9012a0fe2bd77713bf5735962))
* **ics:** read events without an ID ([f93c03d](https://github.com/404Simon/hytte/commit/f93c03d9c08934afd0ecd5fbf4a80542b5ac80c2))
* limit the dependency update to zbus ([53cadd8](https://github.com/404Simon/hytte/commit/53cadd8c5a8813c0b001ee668a7c69c98937578e))
* **server:** allow logins from known networks ([33a1356](https://github.com/404Simon/hytte/commit/33a1356c5d22ac47dbdc6a77e279318aec1bee02))
* **server:** keep a failed sync to its calendar ([acda0cc](https://github.com/404Simon/hytte/commit/acda0cc829f7598275adcd73e91b936a4839031b))
* **server:** limit invite emails per member ([b0c37b0](https://github.com/404Simon/hytte/commit/b0c37b036ffc855bd29f700fae5ff95143407a72))
* **server:** limit requests for reset links ([7131825](https://github.com/404Simon/hytte/commit/7131825d30a669a19859c54c5b92f75aef1aced7))
* **web:** check dragged data for files explicitly ([e8548cb](https://github.com/404Simon/hytte/commit/e8548cb52ba81001faa4768bd64c401f153d787a))


### Performance Improvements

* **android:** share the date formatters ([9e885f8](https://github.com/404Simon/hytte/commit/9e885f885ea7467d6d695875cf22eb001181c410))
* **android:** skip banner parts off screen ([45d53d4](https://github.com/404Simon/hytte/commit/45d53d464c85714ea20da31dfdc5bb72e09802a7))
* **core:** skip to the wanted dates of a series ([397cea3](https://github.com/404Simon/hytte/commit/397cea31928526aa574c5605756edac7a0c73b27))
* **ics:** check excluded dates in one pass ([1d819fa](https://github.com/404Simon/hytte/commit/1d819fa256f8dd94258607dbb1ee034e44a4e10e))
* **server:** expand events off the async threads ([93919ec](https://github.com/404Simon/hytte/commit/93919ec4889f95b3b377d3038fdf9320d8747904))

## [1.3.0](https://github.com/404Simon/hytte/compare/v1.2.0...v1.3.0) (2026-12-29)


### Features

* **android:** open the sidebar ([d612dfb](https://github.com/404Simon/hytte/commit/d612dfbb7bfdb5f6f8b6d0069740f7e4e11496cb))
* **android:** reorder the sidebar ([596a5a6](https://github.com/404Simon/hytte/commit/596a5a6481a4f6fd6fc143b50b45aa67b341b1c4))
* **apps:** show passwords on request ([fa99409](https://github.com/404Simon/hytte/commit/fa994098d183715d461770e9df254592d48a5e02))
* **web:** open the sidebar on phones and tablets ([4220062](https://github.com/404Simon/hytte/commit/4220062ac521115262e7b746df55bdf5d9d6d8f6))


### Bug Fixes

* **web:** hide at once with reduced motion ([f7292d6](https://github.com/404Simon/hytte/commit/f7292d674502af23f4799cdaa7378197a7d03210))
* **web:** load the body font before rendering ([0953033](https://github.com/404Simon/hytte/commit/0953033af00719c52263e1ba241ed629d8964457))
* **web:** load the heading font before rendering ([ef3ae34](https://github.com/404Simon/hytte/commit/ef3ae34499919e89c49c813868e9d48d6d458625))

## [1.2.0](https://github.com/404Simon/hytte/compare/v1.1.0...v1.2.0) (2026-12-29)


### Features

* **android:** show the password on request ([f389e48](https://github.com/404Simon/hytte/commit/f389e48ddcb3efdb6cc2f113c6bc56f44ff50b75))
* **apps:** send custom HTTP headers ([ed65372](https://github.com/404Simon/hytte/commit/ed65372808359ddde5694b41fc5043eb10eea337))


### Bug Fixes

* **android:** keep the login form above the keyboard ([113c313](https://github.com/404Simon/hytte/commit/113c3130047c57001565653e5b6cccfcee90a474))

## [1.1.0](https://github.com/404Simon/hytte/compare/v1.0.0...v1.1.0) (2026-12-28)


### Features

* **android:** add an agenda widget ([36812d3](https://github.com/404Simon/hytte/commit/36812d3b657d2eafa5948b93100f974f480f02b0))
* **android:** add the admin page ([e825ae5](https://github.com/404Simon/hytte/commit/e825ae50452d3f39c8d7b4de7bf5fd065f6726a9))
* **android:** add the app with login and views ([e9eb9d3](https://github.com/404Simon/hytte/commit/e9eb9d391b599da478412c3a0c9d738fc031ccc4))
* **android:** add the inbox and settings ([2bda7e2](https://github.com/404Simon/hytte/commit/2bda7e2d73a05ce117e1410e7ba406e9dd5672ac))
* **android:** add the Kotlin bridge ([49619d1](https://github.com/404Simon/hytte/commit/49619d1a366e208331dfac4ca1598edce5dc2292))
* **android:** connect Google accounts ([a6137ac](https://github.com/404Simon/hytte/commit/a6137ac7a74dc101161459dc086f66a066bd76c4))
* **android:** create, change and delete events ([1cb476f](https://github.com/404Simon/hytte/commit/1cb476f18c86fef1badce6acbe085fcb66c65cc5))
* **android:** manage calendars ([22a6f76](https://github.com/404Simon/hytte/commit/22a6f7686fe17e8be28e550a92bbb8703be1c762))
* **android:** manage projects and people ([373d39e](https://github.com/404Simon/hytte/commit/373d39eef2ce8223e8c52c106d9a678b0fcd7cf7))
* **android:** remind of events ([93652b4](https://github.com/404Simon/hytte/commit/93652b463992bf09ca9402599ab06145a449c1c7))
* **android:** search events ([5f95bf6](https://github.com/404Simon/hytte/commit/5f95bf6d9a4bc2d220cb7a5d1a3db8bedea9022b))
* **android:** subscribe to calendars ([568f46b](https://github.com/404Simon/hytte/commit/568f46bf03520ff99bac854548bcf766358acea1))
* ask about project invites on opening ([8efff06](https://github.com/404Simon/hytte/commit/8efff068e60012aba67e3ea93b140dbf3538009c))
* **cli:** add the hytte command and daemon ([b93c82b](https://github.com/404Simon/hytte/commit/b93c82b3e69444d23e21d95cbbf3d6f2299a942a))
* **client:** add a shared Rust client ([ab54a87](https://github.com/404Simon/hytte/commit/ab54a870f8b074addf2b5694b9b4cfa30847efd9))
* **desktop:** add deb and rpm packages ([67fe895](https://github.com/404Simon/hytte/commit/67fe895506a888649be9a81535aa72c176639c1a))
* **desktop:** add subscriptions and Google ([ac99003](https://github.com/404Simon/hytte/commit/ac99003a66f983afde4e36c6b366c34a7b6d3e72))
* **desktop:** add the admin pages ([2c03a58](https://github.com/404Simon/hytte/commit/2c03a5886f999ab593f280f858596d2fffd12fd6))
* **desktop:** add the inbox and settings ([64a53c0](https://github.com/404Simon/hytte/commit/64a53c0d5a2eecf03ef9c5a5ad17208a15ad1264))
* **desktop:** add the window ([0c6b5b7](https://github.com/404Simon/hytte/commit/0c6b5b7ea432d20442d02fe6c2f30a0ba9ee2eeb))
* **desktop:** create and edit events ([87cdbd0](https://github.com/404Simon/hytte/commit/87cdbd022a92e5d5c64e680510c3d768aa6c6d8b))
* **desktop:** link to the password reset ([aa8dc41](https://github.com/404Simon/hytte/commit/aa8dc41e2b8208f2517e01b2f562b5ac3ab249b4))
* **desktop:** manage projects and calendars ([f39296e](https://github.com/404Simon/hytte/commit/f39296e27440267ba4f43dbcfc635ed3906adf39))
* **desktop:** open events from reminders ([2f9321e](https://github.com/404Simon/hytte/commit/2f9321edca901aa325ea58f2bf015d33b0bccc75))
* **desktop:** package it with Nix ([e76c7e0](https://github.com/404Simon/hytte/commit/e76c7e081fb9f77ed8c3fd4333cb7fd82f9d46a0))
* **desktop:** search events ([8ccf1fc](https://github.com/404Simon/hytte/commit/8ccf1fcc08c52de896e06de1bde22eb131968428))
* **desktop:** sort the sidebar ([88dc879](https://github.com/404Simon/hytte/commit/88dc8796865f2b2eeb4cb1d9fd912c1533195005))
* **server:** lead Google logins back to the app ([0f2fa07](https://github.com/404Simon/hytte/commit/0f2fa07b7d9439245ccbbf04a679be24798ee0d8))


### Bug Fixes

* **desktop:** click only the topmost dialog ([60335d7](https://github.com/404Simon/hytte/commit/60335d73c894b00de992ddecb5f2c9dc3e4eae1a))
* **desktop:** retry the font download ([3e696a2](https://github.com/404Simon/hytte/commit/3e696a2697a71294f5ecee89963c0be7ffd669ea))
* **server:** share all event details with members ([b271806](https://github.com/404Simon/hytte/commit/b271806767b1350e0efc9f811a822163a48618bd))


### Performance Improvements

* **android:** keep work off the main thread ([d734e52](https://github.com/404Simon/hytte/commit/d734e527ad45d55b0acabd31087b79838ae8a5e2))
* **android:** shrink the app ([d4a6519](https://github.com/404Simon/hytte/commit/d4a65196ab16d0a6e06d2ecc67392530fb471508))
* **texts:** name days and months without chrono ([bf2e5d6](https://github.com/404Simon/hytte/commit/bf2e5d693bc07740cd93b706b9ff52fb353aee0d))

## 1.0.0 (2026-12-28)


### Features

* **core:** expand repeating events ([53ca293](https://github.com/404Simon/hytte/commit/53ca2930dc1533f58ecf43c05c9e80354ce33cad))
* **core:** find texts and the closest occurrence ([d86c79e](https://github.com/404Simon/hytte/commit/d86c79e72b65eb8d9a21e4cdae6d895d76b8c1e2))
* **core:** model event times and time zones ([036e2d9](https://github.com/404Simon/hytte/commit/036e2d9b2b48d85f223793e2a3acfd682375b97e))
* **core:** start a schedule at its first match ([0c4340d](https://github.com/404Simon/hytte/commit/0c4340d8f3856bb5bba080bcbb8b723c0dc73a14))
* **docker:** add the server image ([3c76519](https://github.com/404Simon/hytte/commit/3c7651954bdc4c99a32b7d8085c2c7de8d8acede))
* **ics:** read events from iCalendar files ([33432c2](https://github.com/404Simon/hytte/commit/33432c21f44d700a3786c63f4140ec11a0e9b06a))
* **ics:** read recurrence rules on their own ([87a8531](https://github.com/404Simon/hytte/commit/87a8531f5719a9af7b4ec397f0e5a2228ceecce5))
* **ics:** tell busy events from free ones ([2844148](https://github.com/404Simon/hytte/commit/2844148f60968c8d790fa0244404772dc0998c6c))
* invite guests and create Google Meet links ([a837b52](https://github.com/404Simon/hytte/commit/a837b5244dd265670e10584bfc8fa3ceee5e59ea))
* send reminders as push messages ([dbc13f9](https://github.com/404Simon/hytte/commit/dbc13f965fb0ebcf92c7488b7dfdc73d265c92b4))
* **server:** add an inbox for invites and news ([a8b1138](https://github.com/404Simon/hytte/commit/a8b113816f077200d9ad832bb4c50d41f5fd2a9a))
* **server:** add calendars to projects ([03c0ff1](https://github.com/404Simon/hytte/commit/03c0ff1bde94472f0bea7d1f344f05a2ad1f6052))
* **server:** add events with exceptions ([6452315](https://github.com/404Simon/hytte/commit/64523156e9dd3a501c6d2b4f9aa98a2a07e25e25))
* **server:** add members and invites ([113bc4b](https://github.com/404Simon/hytte/commit/113bc4b03bb97bc35bac160291f218086177bef2))
* **server:** add projects ([2ff2fae](https://github.com/404Simon/hytte/commit/2ff2faece9c5e6391a2e0d29a7ba40baea012247))
* **server:** add reminders and personal colors ([dcbdf1e](https://github.com/404Simon/hytte/commit/dcbdf1e2606ecc4a9c0eb7940738f18fef0fd3af))
* **server:** add workspace with a health check ([a1558be](https://github.com/404Simon/hytte/commit/a1558be9872c18431364dc72114e879ada595771))
* **server:** choose participants and answer events ([5aa1857](https://github.com/404Simon/hytte/commit/5aa18576ddf5eed9d8cd9105d137d0d44dc6d48b))
* **server:** copy the database every night ([bb04165](https://github.com/404Simon/hytte/commit/bb0416537ccff0a889c7c343174cacc675517661))
* **server:** describe the API in an OpenAPI file ([00720f1](https://github.com/404Simon/hytte/commit/00720f1b46caaeda5ae6f39f9d82193867934775))
* **server:** invite people to one occurrence ([11d1c83](https://github.com/404Simon/hytte/commit/11d1c83bc0303bc7d5d83c78247d2190cbd24952))
* **server:** invite people to projects ([86e3bfe](https://github.com/404Simon/hytte/commit/86e3bfed6eb86b08547a50162fdb2472fd8b656c))
* **server:** keep a sidebar for each account ([84f4378](https://github.com/404Simon/hytte/commit/84f4378818b0406d8edb4dec54c46a53cfe84270))
* **server:** keep browser sessions in a cookie ([7affc4e](https://github.com/404Simon/hytte/commit/7affc4e6b59524f38a50b0ae167338258207a552))
* **server:** keep deleted events for 30 days ([5537cc9](https://github.com/404Simon/hytte/commit/5537cc9ce8ac81c3b086f5aba395b8c6c968333c))
* **server:** let admins manage shared projects ([cf7c26f](https://github.com/404Simon/hytte/commit/cf7c26f80e0d66d5a21421e7970f456bf328c8aa))
* **server:** limit failed logins per client ([f2986ea](https://github.com/404Simon/hytte/commit/f2986eaae883b7470c4e1569529ac65c8dc9ce8b))
* **server:** log in as the first admin ([b3a243a](https://github.com/404Simon/hytte/commit/b3a243a30b6526e5c2315c5e2ef9d2b6c916fb2e))
* **server:** manage passwords, roles and users ([d84ed6e](https://github.com/404Simon/hytte/commit/d84ed6e2f47d95697369eb262a8f37097251f776))
* **server:** manage project members ([26291b4](https://github.com/404Simon/hytte/commit/26291b4c162ad749c3da7bbd0a6c12318e3437c3))
* **server:** remember hidden calendars ([00732e5](https://github.com/404Simon/hytte/commit/00732e54d309c56265609753da85a889a4ab5748))
* **server:** report deleted calendars in the inbox ([cbdddb5](https://github.com/404Simon/hytte/commit/cbdddb5fddc67a63d57de3852656533a6bb1104e))
* **server:** reset forgotten passwords ([aefe081](https://github.com/404Simon/hytte/commit/aefe081162bc06c8bcb50fd742b60586fc5dfe22))
* **server:** send invites by email ([7347385](https://github.com/404Simon/hytte/commit/73473857267e88ca94e25c99c2ed9ae9a78d6a2c))
* **server:** share texts and store each language ([543d2bd](https://github.com/404Simon/hytte/commit/543d2bda2a8624057abd9d710dcec53c7f720a3f))
* **server:** show who sent an invite link ([249ebf0](https://github.com/404Simon/hytte/commit/249ebf0c9436c4670708e050fdbf172ba3d669f3))
* **server:** subscribe to calendars ([72c1b66](https://github.com/404Simon/hytte/commit/72c1b665c84696c9019a3e4b7338f99a9fdde7a4))
* **server:** sync calendars and events live ([d3db16c](https://github.com/404Simon/hytte/commit/d3db16cc17b3b6316cd8af8942deb2f39e87f8e5))
* **server:** sync with Google Calendar ([48626bd](https://github.com/404Simon/hytte/commit/48626bdee2233fc3a4f8cf138174456f41ea8163))
* show all details of Google events ([94c09cd](https://github.com/404Simon/hytte/commit/94c09cdd67cd3e81ecb2cf74d7234fe2b36f6e4f))
* **web:** add invite, password and settings pages ([97a2a3a](https://github.com/404Simon/hytte/commit/97a2a3a5b4cc6f2822225f22c27e7af2e3887fc2))
* **web:** add subscribed calendars ([74b2ffd](https://github.com/404Simon/hytte/commit/74b2ffd6acb187f109cfc52f33f52bec2fcc2c93))
* **web:** add the admin pages ([ea1cb00](https://github.com/404Simon/hytte/commit/ea1cb0065f0253c86f5c27bbd37f7369e7099db5))
* **web:** add the inbox ([3ab90d8](https://github.com/404Simon/hytte/commit/3ab90d840f8528d45aa7ca3edca51e31050544bd))
* **web:** add the web app with a login page ([42dbb8d](https://github.com/404Simon/hytte/commit/42dbb8d49e5fb5a73549fe9701b01ca75c0e2290))
* **web:** add week and agenda views ([ceac5a2](https://github.com/404Simon/hytte/commit/ceac5a20c4abeff0a163ad7e9018d7c386b99ee7))
* **web:** choose reminders and turn them on ([74e52b2](https://github.com/404Simon/hytte/commit/74e52b252a2d0034051fd870a2baf48d29b4e11b))
* **web:** connect Google calendars ([cbf095a](https://github.com/404Simon/hytte/commit/cbf095ac6f8d5cfcce46b438fc2d335fd314596d))
* **web:** create and edit events ([7d6fae7](https://github.com/404Simon/hytte/commit/7d6fae736f69f35bf4f5f12217aa92c884231e78))
* **web:** fade other events while one is open ([67f3b51](https://github.com/404Simon/hytte/commit/67f3b5167b6ace933cc4dea459234740d2520ae0))
* **web:** filter search results ([cb796f4](https://github.com/404Simon/hytte/commit/cb796f42992a59223bd29def0ce35553321d2123))
* **web:** fold, hide and order projects ([bbb68f6](https://github.com/404Simon/hytte/commit/bbb68f6ee5b693ef8fbbbc13fdf5599bf09b0353))
* **web:** hide a calendar from the sidebar ([cf5524e](https://github.com/404Simon/hytte/commit/cf5524e87cbdb1a6392bc769d2ef5cbd49bec364))
* **web:** keep a live local copy of the projects ([7d97b67](https://github.com/404Simon/hytte/commit/7d97b6764cab387b90c5fa784fbb8152e5399be9))
* **web:** keep an event open while paging ([0d4981e](https://github.com/404Simon/hytte/commit/0d4981e81a64606c235925985cfd5292379b0db5))
* **web:** manage projects, calendars and members ([ec2aa36](https://github.com/404Simon/hytte/commit/ec2aa3663dce69aee0e67b198d32fd1c0e601f5d))
* **web:** open events to answer or delete them ([eb2dad5](https://github.com/404Simon/hytte/commit/eb2dad557c3cf2674870c2af8d3f7a6fe20ea765))
* **web:** search events ([8c29606](https://github.com/404Simon/hytte/commit/8c29606fb48123caa2ab5dbb97997aa81881855d))
* **web:** show projects in a month view ([5e270d9](https://github.com/404Simon/hytte/commit/5e270d925a58867740454dc6ea0e98cac74eb4c2))
* **web:** use slim rounded scrollbars ([d3a7274](https://github.com/404Simon/hytte/commit/d3a7274a7a2344003dc4c7f15f25475941d3c576))


### Bug Fixes

* keep guests when events move or split ([5953207](https://github.com/404Simon/hytte/commit/5953207fa55ffd5c5dde35ae8774fe0d000bec55))
* **server:** bind invite links to their email ([c76475a](https://github.com/404Simon/hytte/commit/c76475adf04062f3e53d788ad76b83b3c11af8cc))
* **server:** cap concurrent password hashing ([51a38be](https://github.com/404Simon/hytte/commit/51a38bedaa190263f2b9ecc431dab62522595ff5))
* **server:** drop a former owner's invites ([70b34e4](https://github.com/404Simon/hytte/commit/70b34e4e7adbf8137e7239b20b25ea7c6fc3e419))
* **server:** expire unused sessions ([4139e41](https://github.com/404Simon/hytte/commit/4139e416259619a0ff793539a13c51639051c1fe))
* **server:** limit login attempts per account ([597b1ff](https://github.com/404Simon/hytte/commit/597b1ff1b37a79ba84079bb8f642e2422f4abd0b))
* **server:** refuse writes from other sites ([330bf2e](https://github.com/404Simon/hytte/commit/330bf2ed19ccb37ea36ea07014036ab6cc66917a))
* **server:** send security headers on the API ([4568c9d](https://github.com/404Simon/hytte/commit/4568c9dba516864fc03446a364d24be224f370db))
* **server:** stop one client blocking an account ([c796fda](https://github.com/404Simon/hytte/commit/c796fda343faf25b642663193d9115100353a5aa))
* **server:** tell people their invite is gone ([d54c963](https://github.com/404Simon/hytte/commit/d54c96301dfd8cac9166f7344f3344d3e9d79862))
* **server:** unlink removed subscriptions ([4278f5c](https://github.com/404Simon/hytte/commit/4278f5ccea2dd32e62378d7f420c54edca2b6bc1))
* start everything with just dev ([054a2b7](https://github.com/404Simon/hytte/commit/054a2b77da7eaed3ca4c8e375328dff84d1b6f2c))
* **web:** align week columns in WebKit ([7cf4cbe](https://github.com/404Simon/hytte/commit/7cf4cbe7885c14f6bf425afdeff78f67e1829058))
* **web:** explain browsers without push ([5aee520](https://github.com/404Simon/hytte/commit/5aee52077157ee50011474f29ecfa8a429ed963d))
* **web:** guide admins to Google test users ([5b2ca73](https://github.com/404Simon/hytte/commit/5b2ca731caacaa96a33ffb6b407c89278dea4efe))
* **web:** hide the Google setup once it is done ([2914d20](https://github.com/404Simon/hytte/commit/2914d200256d222e8881fd26d08c7dc192d2dadf))
* **web:** keep long text inside its container ([a1316a8](https://github.com/404Simon/hytte/commit/a1316a87616bf71e809a5aa9206f49d77d3c0047))
* **web:** keep the hover of a day behind events ([a332fe2](https://github.com/404Simon/hytte/commit/a332fe2f301e9c889e3cea15d99b5aef3a2d3b0a))
* **web:** let taps pass through messages ([570b026](https://github.com/404Simon/hytte/commit/570b02607dbda12c5527de3b986c0db971d6e3a7))
* **web:** make the week in the small month visible ([d8a4961](https://github.com/404Simon/hytte/commit/d8a49610f12cb5604f824b0dcb58f83f8b31d66c))
* **web:** name the link to calendar settings ([4a03934](https://github.com/404Simon/hytte/commit/4a03934ff07b96854763af68cbbc3d0556981c03))
* **web:** polish the calendar and fix bugs ([226aab1](https://github.com/404Simon/hytte/commit/226aab13485a319f7d441c94a9fa431706647e16))
* **web:** remove subscribed calendars by link ([a347595](https://github.com/404Simon/hytte/commit/a347595f54fb8bd3d9c8b2446a63cb5212949f66))
* **web:** say how long a login block lasts ([6fe96b3](https://github.com/404Simon/hytte/commit/6fe96b3678fda5a12bf04eb00c2de47e504184c6))


### Performance Improvements

* switch Google calendars at once ([3c20a38](https://github.com/404Simon/hytte/commit/3c20a38e1c4b07de09c5e6a664be667573b91f7d))
