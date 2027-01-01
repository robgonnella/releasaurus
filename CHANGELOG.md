# [1.5.0-rc.2](https://github.com/robgonnella/releasaurus/compare/v1.5.0-rc.1...v1.5.0-rc.2) - 2027-01-01

### 🚀 Features

- accepts a signing key from the CLI [_(3b4c9480)_](https://github.com/robgonnella/releasaurus/commit/3b4c9480645eaf8067684a9e8e30245974943e01) _(Rob Gonnella)_ [_(PR 452)_](https://github.com/robgonnella/releasaurus/pull/452)

- signs commits and tags in hybrid mode [_(3f9a1b6e)_](https://github.com/robgonnella/releasaurus/commit/3f9a1b6ed31b7d74fe9a266a1f9ef0911a506743) _(Rob Gonnella)_ [_(PR 451)_](https://github.com/robgonnella/releasaurus/pull/451)

- adds an in-process SSH signer [_(8fe9bcda)_](https://github.com/robgonnella/releasaurus/commit/8fe9bcdabfb6f304a5bd6349a996a443950bee39) _(Rob Gonnella)_ [_(PR 450)_](https://github.com/robgonnella/releasaurus/pull/450)

### 🐛 Bug Fixes

- uses git_user for tags in hybrid mode [_(2b78158f)_](https://github.com/robgonnella/releasaurus/commit/2b78158f2f52b36b1f3a00a35562cb45e3e460ce) _(Rob Gonnella)_ [_(PR 448)_](https://github.com/robgonnella/releasaurus/pull/448)

- uses the forge's PR metadata format in hybrid mode [_(3d3808a5)_](https://github.com/robgonnella/releasaurus/commit/3d3808a550ff37419ebc6440f06e3ee06353c958) _(Rob Gonnella)_ [_(PR 447)_](https://github.com/robgonnella/releasaurus/pull/447)

- lets release finish a partly published release PR [_(c752e054)_](https://github.com/robgonnella/releasaurus/commit/c752e054b0b9a143103e0976f7d5c3eb23c6aa8c) _(Rob Gonnella)_ [_(PR 446)_](https://github.com/robgonnella/releasaurus/pull/446)

- logs how to remove a commit that could not be pushed [_(d2686c7a)_](https://github.com/robgonnella/releasaurus/commit/d2686c7ae4aa6e79430ab9ddf045ecef5b2717d2) _(Rob Gonnella)_ [_(PR 445)_](https://github.com/robgonnella/releasaurus/pull/445)

- keeps the changelog out of start-next commits [_(d10c9c3c)_](https://github.com/robgonnella/releasaurus/commit/d10c9c3c619708d144cc4e33dc15624c070a9679) _(Rob Gonnella)_ [_(PR 444)_](https://github.com/robgonnella/releasaurus/pull/444)

- requires the base branch for release-pr in hybrid mode [_(dfc9ea75)_](https://github.com/robgonnella/releasaurus/commit/dfc9ea759b50410c9e5b95e3d76716686fe68cae) _(Rob Gonnella)_ [_(PR 443)_](https://github.com/robgonnella/releasaurus/pull/443)

- refuses to commit from the wrong checkout in hybrid mode [_(16dd9fec)_](https://github.com/robgonnella/releasaurus/commit/16dd9fec6d22f6b9904e3373840368804231abd4) _(Rob Gonnella)_ [_(PR 442)_](https://github.com/robgonnella/releasaurus/pull/442)

- fails when a hybrid mode push is rejected [_(fe0b3d68)_](https://github.com/robgonnella/releasaurus/commit/fe0b3d684204c093e5932aaa6cf0f4c7fb823308) _(Rob Gonnella)_ [_(PR 441)_](https://github.com/robgonnella/releasaurus/pull/441)

### 📚 Documentation

- explains how git_user affects commit signing [_(f2507511)_](https://github.com/robgonnella/releasaurus/commit/f2507511aaeb9278c28fe1aae8cc40f200d8d1b9) _(Rob Gonnella)_ [_(PR 449)_](https://github.com/robgonnella/releasaurus/pull/449)

- explains the two docker images and fixes CI examples [_(41016288)_](https://github.com/robgonnella/releasaurus/commit/41016288a400fb7c2da124bcd1f8430eab9cc845) _(Rob Gonnella)_ [_(PR 438)_](https://github.com/robgonnella/releasaurus/pull/438)

# [1.5.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v1.4.2...v1.5.0-rc.1) - 2026-12-29

### 🚀 Features

- searches common locations for releasaurus.toml [_(a4dd82d4)_](https://github.com/robgonnella/releasaurus/commit/a4dd82d46428f5e04b6c5bb0027e272a56abfae4) _(Rob Gonnella)_ [_(PR 430)_](https://github.com/robgonnella/releasaurus/pull/430)

### 🐛 Bug Fixes

- restores cross builds broken by TOML 1.1 syntax [_(b89a32a2)_](https://github.com/robgonnella/releasaurus/commit/b89a32a25895cbd3721a59aa7b126812359a8309) _(Rob Gonnella)_ [_(PR 437)_](https://github.com/robgonnella/releasaurus/pull/437)

- resolve annotated and lightweight tags to their commit [_(0badbd7d)_](https://github.com/robgonnella/releasaurus/commit/0badbd7d40d26ce868304ecc126eb253521fd534) _(Rob Gonnella)_ [_(PR 433)_](https://github.com/robgonnella/releasaurus/pull/433)

- includes git as dependency in alpine image [_(c4f1f17a)_](https://github.com/robgonnella/releasaurus/commit/c4f1f17a0989965b383ba192578e44bb63cfee57) _(Rob Gonnella)_ [_(PR 432)_](https://github.com/robgonnella/releasaurus/pull/432)

### 🚜 Refactor

- narrows the public API of the library crates [_(eaeee7ff)_](https://github.com/robgonnella/releasaurus/commit/eaeee7ff7d9c5cf984d8ea1f8e0f956a5e8c5c9b) _(Rob Gonnella)_ [_(PR 437)_](https://github.com/robgonnella/releasaurus/pull/437)

- reports wrapped errors once and unifies error types [_(a1217418)_](https://github.com/robgonnella/releasaurus/commit/a1217418ab238b23bd1a5c7f7e749f06df62bfc1) _(Rob Gonnella)_ [_(PR 437)_](https://github.com/robgonnella/releasaurus/pull/437)

- moves shared domain types into their own crate [_(f67b512c)_](https://github.com/robgonnella/releasaurus/commit/f67b512c47c2ab4fab082be2b786c3086ca321a5) _(Rob Gonnella)_ [_(PR 437)_](https://github.com/robgonnella/releasaurus/pull/437)

- separates core into multiple crates [_(67ed9920)_](https://github.com/robgonnella/releasaurus/commit/67ed9920e8a8b57c7fc8558966f4e1e690626c47) _(Rob Gonnella)_ [_(PR 437)_](https://github.com/robgonnella/releasaurus/pull/437)

- replace unmaintained merge crate with a Merge trait [_(e2cad8ac)_](https://github.com/robgonnella/releasaurus/commit/e2cad8ac4f2ea5a1fcb5d0ca833e7baf06ed336b) _(Rob Gonnella)_ [_(PR 435)_](https://github.com/robgonnella/releasaurus/pull/435)

### 📚 Documentation

- describes the split crates and updates contributor docs [_(e396d106)_](https://github.com/robgonnella/releasaurus/commit/e396d1069501a4f9aa6efd473a0271b305504047) _(Rob Gonnella)_ [_(PR 437)_](https://github.com/robgonnella/releasaurus/pull/437)

- fix library API examples and compile them in doc tests [_(1fe16d83)_](https://github.com/robgonnella/releasaurus/commit/1fe16d83ff135fff96c2ecbc8d25d2d3e1d2612e) _(Rob Gonnella)_ [_(PR 430)_](https://github.com/robgonnella/releasaurus/pull/430)

### 🧪 Testing

- adds test for resolving default versioning [_(f1566307)_](https://github.com/robgonnella/releasaurus/commit/f1566307f750f30043efc9c47b9b3dcf387822b0) _(Rob Gonnella)_ [_(PR 436)_](https://github.com/robgonnella/releasaurus/pull/436)

# [1.4.2](https://github.com/robgonnella/releasaurus/compare/v1.4.1...v1.4.2) - 2026-12-15

### 🐛 Bug Fixes

- fixes minor issue in changelog formatting [_(8d2c7ffc)_](https://github.com/robgonnella/releasaurus/commit/8d2c7ffcbf53782cc93b3d73f7ccfb8cf9821f87) _(Rob Gonnella)_ [_(PR 424)_](https://github.com/robgonnella/releasaurus/pull/424)

# [1.4.1](https://github.com/robgonnella/releasaurus/compare/v1.4.0...v1.4.1) - 2026-11-19

### 🐛 Bug Fixes

- _(gitlab)_ fixes issue with insecure schemes and ports [_(02232804)_](https://github.com/robgonnella/releasaurus/commit/022328046a79a4a342a8bcc7d6a8deb7cd45f6a8) (Rob Gonnella) ([PR 422](https://github.com/robgonnella/releasaurus/pull/422))

# [1.4.0](https://github.com/robgonnella/releasaurus/compare/v1.4.0-rc.2...v1.4.0) - 2026-11-14

### 🚀 Features

- _(versioning)_ add %i release counter to strftime version types [_(949eeaa4)_](https://github.com/robgonnella/releasaurus/commit/949eeaa4e0f3cce1ec57df1fdfe7ff147dc097c6) (Rob Gonnella) ([PR 394](https://github.com/robgonnella/releasaurus/pull/394))

### 🐛 Bug Fixes

- preserves package-lock.json indentation and trailing newline [_(9ae7f3a6)_](https://github.com/robgonnella/releasaurus/commit/9ae7f3a64955601464c05a84bfd3621c7ceaf34c) (Rob Gonnella) ([PR 418](https://github.com/robgonnella/releasaurus/pull/418))

- bumps Poetry base version when project version is dynamic [_(a4c2b9aa)_](https://github.com/robgonnella/releasaurus/commit/a4c2b9aac0ee71b96fa99dfb724f9acd195c257a) (Rob Gonnella) ([PR 417](https://github.com/robgonnella/releasaurus/pull/417))

- preserves package.json indentation and trailing newline [_(06721004)_](https://github.com/robgonnella/releasaurus/commit/06721004e4eac042d1e03cf283ceab300a229a0f) (Rob Gonnella) ([PR 416](https://github.com/robgonnella/releasaurus/pull/416))

- uses 8-character short commit IDs on every forge [_(ea00ea0f)_](https://github.com/robgonnella/releasaurus/commit/ea00ea0f0660d39459f23e55528e8d3225a1c5b8) (Rob Gonnella) ([PR 415](https://github.com/robgonnella/releasaurus/pull/415))

- keeps existing range prefix when bumping npm workspace deps [_(4c3384a3)_](https://github.com/robgonnella/releasaurus/commit/4c3384a31d3b3dbf917a0f47cb7ec89155aba110) (Rob Gonnella) ([PR 414](https://github.com/robgonnella/releasaurus/pull/414))

- updates npm workspace members correctly in package-lock.json [_(5875843b)_](https://github.com/robgonnella/releasaurus/commit/5875843bb4b139557c7173aeda82930543450ec9) (Rob Gonnella) ([PR 413](https://github.com/robgonnella/releasaurus/pull/413))

- resolves annotated tags to their commits in Azure DevOps [_(fbc6841a)_](https://github.com/robgonnella/releasaurus/commit/fbc6841a934ed27b124106a8915a128f6512fb11) (Rob Gonnella) ([PR 412](https://github.com/robgonnella/releasaurus/pull/412))

- matches tag prefixes literally in every forge [_(98b0cb83)_](https://github.com/robgonnella/releasaurus/commit/98b0cb8331d45304b88b0f004a0925d8961bf972) (Rob Gonnella) ([PR 410](https://github.com/robgonnella/releasaurus/pull/410))

- matches scoped and multi-specifier entries in yarn.lock [_(51e7552e)_](https://github.com/robgonnella/releasaurus/commit/51e7552ee5aa9ce6e9bea417666cc60d7b027158) (Rob Gonnella) ([PR 409](https://github.com/robgonnella/releasaurus/pull/409))

- skips pyproject version bump only when version is dynamic [_(6efd3f03)_](https://github.com/robgonnella/releasaurus/commit/6efd3f03e784a87c32715832e5ee43336d7bbfb5) (Rob Gonnella) ([PR 408](https://github.com/robgonnella/releasaurus/pull/408))

- lists correct file paths for the first commit in local forge [_(c7842198)_](https://github.com/robgonnella/releasaurus/commit/c7842198622c1379c58a454fb13550891d5996b7) (Rob Gonnella) ([PR 407](https://github.com/robgonnella/releasaurus/pull/407))

- matches custom increment regexes against the full commit message [_(6409ba45)_](https://github.com/robgonnella/releasaurus/commit/6409ba45d79753e5939c489367264366cac77fcb) (Rob Gonnella) ([PR 406](https://github.com/robgonnella/releasaurus/pull/406))

- matches GitLab tags by exact name in get_tag [_(af4c83ef)_](https://github.com/robgonnella/releasaurus/commit/af4c83ef3c68cb0c3f71f375f32c3750a702d7c8) (Rob Gonnella) ([PR 405](https://github.com/robgonnella/releasaurus/pull/405))

- preserves inherited Cargo versions and bumps workspace.package [_(b23573d6)_](https://github.com/robgonnella/releasaurus/commit/b23573d6ca7c09a0c9e85c4a82913609a9a8a95e) (Rob Gonnella) ([PR 404](https://github.com/robgonnella/releasaurus/pull/404))

- releases every package in a shared release PR [_(51d6b37a)_](https://github.com/robgonnella/releasaurus/commit/51d6b37a2928d04eccbcf5f08c2d989caa205742) (Rob Gonnella) ([PR 402](https://github.com/robgonnella/releasaurus/pull/402))

- keeps prerelease cycle commits when aggregating in monorepos [_(9014a3d3)_](https://github.com/robgonnella/releasaurus/commit/9014a3d3a68ec7ad8ac5287066e1c6c93ee69c44) (Rob Gonnella) ([PR 403](https://github.com/robgonnella/releasaurus/pull/403))

- fixes issue with seaching tags in local and azure forges [_(a291b8ae)_](https://github.com/robgonnella/releasaurus/commit/a291b8ae2b06b97774f654f9619aa4ce0a476737) (Rob Gonnella) ([PR 401](https://github.com/robgonnella/releasaurus/pull/401))

- _(gitea/forgejo)_ fixes issue with pagination [_(eb213a0c)_](https://github.com/robgonnella/releasaurus/commit/eb213a0cf554c514933766902b99780b046bdcd6) (Rob Gonnella) ([PR 398](https://github.com/robgonnella/releasaurus/pull/398))

- _(forge)_ follow the Link header when paging Gitea and Forgejo tags [_(27f27d3a)_](https://github.com/robgonnella/releasaurus/commit/27f27d3a04ba1b7430ef588e2ff0b96bea80adf0) (Hugo) ([PR 396](https://github.com/robgonnella/releasaurus/pull/396))

### 📚 Documentation

- notes that merge commits can drop older branch commits [_(2869bf0c)_](https://github.com/robgonnella/releasaurus/commit/2869bf0cab93334f573e0e1bd2d627a72e1d0011) (Rob Gonnella) ([PR 411](https://github.com/robgonnella/releasaurus/pull/411))

# [1.4.0-rc.2](https://github.com/robgonnella/releasaurus/compare/v1.4.0-rc.1...v1.4.0-rc.2) - 2026-11-14

### 🐛 Bug Fixes

- preserves package-lock.json indentation and trailing newline [_(9ae7f3a6)_](https://github.com/robgonnella/releasaurus/commit/9ae7f3a64955601464c05a84bfd3621c7ceaf34c) (Rob Gonnella) ([PR 418](https://github.com/robgonnella/releasaurus/pull/418))

- bumps Poetry base version when project version is dynamic [_(a4c2b9aa)_](https://github.com/robgonnella/releasaurus/commit/a4c2b9aac0ee71b96fa99dfb724f9acd195c257a) (Rob Gonnella) ([PR 417](https://github.com/robgonnella/releasaurus/pull/417))

- preserves package.json indentation and trailing newline [_(06721004)_](https://github.com/robgonnella/releasaurus/commit/06721004e4eac042d1e03cf283ceab300a229a0f) (Rob Gonnella) ([PR 416](https://github.com/robgonnella/releasaurus/pull/416))

- uses 8-character short commit IDs on every forge [_(ea00ea0f)_](https://github.com/robgonnella/releasaurus/commit/ea00ea0f0660d39459f23e55528e8d3225a1c5b8) (Rob Gonnella) ([PR 415](https://github.com/robgonnella/releasaurus/pull/415))

- keeps existing range prefix when bumping npm workspace deps [_(4c3384a3)_](https://github.com/robgonnella/releasaurus/commit/4c3384a31d3b3dbf917a0f47cb7ec89155aba110) (Rob Gonnella) ([PR 414](https://github.com/robgonnella/releasaurus/pull/414))

- updates npm workspace members correctly in package-lock.json [_(5875843b)_](https://github.com/robgonnella/releasaurus/commit/5875843bb4b139557c7173aeda82930543450ec9) (Rob Gonnella) ([PR 413](https://github.com/robgonnella/releasaurus/pull/413))

- resolves annotated tags to their commits in Azure DevOps [_(fbc6841a)_](https://github.com/robgonnella/releasaurus/commit/fbc6841a934ed27b124106a8915a128f6512fb11) (Rob Gonnella) ([PR 412](https://github.com/robgonnella/releasaurus/pull/412))

- matches tag prefixes literally in every forge [_(98b0cb83)_](https://github.com/robgonnella/releasaurus/commit/98b0cb8331d45304b88b0f004a0925d8961bf972) (Rob Gonnella) ([PR 410](https://github.com/robgonnella/releasaurus/pull/410))

- matches scoped and multi-specifier entries in yarn.lock [_(51e7552e)_](https://github.com/robgonnella/releasaurus/commit/51e7552ee5aa9ce6e9bea417666cc60d7b027158) (Rob Gonnella) ([PR 409](https://github.com/robgonnella/releasaurus/pull/409))

- skips pyproject version bump only when version is dynamic [_(6efd3f03)_](https://github.com/robgonnella/releasaurus/commit/6efd3f03e784a87c32715832e5ee43336d7bbfb5) (Rob Gonnella) ([PR 408](https://github.com/robgonnella/releasaurus/pull/408))

- lists correct file paths for the first commit in local forge [_(c7842198)_](https://github.com/robgonnella/releasaurus/commit/c7842198622c1379c58a454fb13550891d5996b7) (Rob Gonnella) ([PR 407](https://github.com/robgonnella/releasaurus/pull/407))

- matches custom increment regexes against the full commit message [_(6409ba45)_](https://github.com/robgonnella/releasaurus/commit/6409ba45d79753e5939c489367264366cac77fcb) (Rob Gonnella) ([PR 406](https://github.com/robgonnella/releasaurus/pull/406))

- matches GitLab tags by exact name in get_tag [_(af4c83ef)_](https://github.com/robgonnella/releasaurus/commit/af4c83ef3c68cb0c3f71f375f32c3750a702d7c8) (Rob Gonnella) ([PR 405](https://github.com/robgonnella/releasaurus/pull/405))

- preserves inherited Cargo versions and bumps workspace.package [_(b23573d6)_](https://github.com/robgonnella/releasaurus/commit/b23573d6ca7c09a0c9e85c4a82913609a9a8a95e) (Rob Gonnella) ([PR 404](https://github.com/robgonnella/releasaurus/pull/404))

- releases every package in a shared release PR [_(51d6b37a)_](https://github.com/robgonnella/releasaurus/commit/51d6b37a2928d04eccbcf5f08c2d989caa205742) (Rob Gonnella) ([PR 402](https://github.com/robgonnella/releasaurus/pull/402))

- keeps prerelease cycle commits when aggregating in monorepos [_(9014a3d3)_](https://github.com/robgonnella/releasaurus/commit/9014a3d3a68ec7ad8ac5287066e1c6c93ee69c44) (Rob Gonnella) ([PR 403](https://github.com/robgonnella/releasaurus/pull/403))

- fixes issue with seaching tags in local and azure forges [_(a291b8ae)_](https://github.com/robgonnella/releasaurus/commit/a291b8ae2b06b97774f654f9619aa4ce0a476737) (Rob Gonnella) ([PR 401](https://github.com/robgonnella/releasaurus/pull/401))

### 📚 Documentation

- notes that merge commits can drop older branch commits [_(2869bf0c)_](https://github.com/robgonnella/releasaurus/commit/2869bf0cab93334f573e0e1bd2d627a72e1d0011) (Rob Gonnella) ([PR 411](https://github.com/robgonnella/releasaurus/pull/411))

# [1.4.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v1.3.0...v1.4.0-rc.1) - 2026-11-12

### 🚀 Features

- _(versioning)_ add %i release counter to strftime version types [_(949eeaa)_](https://github.com/robgonnella/releasaurus/commit/949eeaa4e0f3cce1ec57df1fdfe7ff147dc097c6) (Rob Gonnella) ([PR 394](https://github.com/robgonnella/releasaurus/pull/394))

### 🐛 Bug Fixes

- _(gitea/forgejo)_ fixes issue with pagination [_(eb213a0)_](https://github.com/robgonnella/releasaurus/commit/eb213a0cf554c514933766902b99780b046bdcd6) (Rob Gonnella) ([PR 398](https://github.com/robgonnella/releasaurus/pull/398))

- _(forge)_ follow the Link header when paging Gitea and Forgejo tags [_(27f27d3)_](https://github.com/robgonnella/releasaurus/commit/27f27d3a04ba1b7430ef588e2ff0b96bea80adf0) (Hugo) ([PR 396](https://github.com/robgonnella/releasaurus/pull/396))

# [1.3.0](https://github.com/robgonnella/releasaurus/compare/v1.3.0-rc.1...v1.3.0) - 2026-10-13

### 🚀 Features

- adds updater and release_type for helm charts [_(6394e49)_](https://github.com/robgonnella/releasaurus/commit/6394e498ec33f9aa3f9cffe76b92bf5581ed301d) (Rob Gonnella) ([PR 375](https://github.com/robgonnella/releasaurus/pull/375))

- adds full support for CalVer using strftime [_(068e78c)_](https://github.com/robgonnella/releasaurus/commit/068e78c5a37a9fae56e88f2b6ffa9c20d36cca85) (Rob Gonnella) ([PR 390](https://github.com/robgonnella/releasaurus/pull/390))

### 🐛 Bug Fixes

- fixes issue with regex based version updaters [_(a53bb14)_](https://github.com/robgonnella/releasaurus/commit/a53bb14991c788b3554c60c7512dba9740342b5e) (Rob Gonnella) ([PR 375](https://github.com/robgonnella/releasaurus/pull/375))

# [1.3.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v1.2.3...v1.3.0-rc.1) - 2026-10-07

### 🚀 Features

- adds full support for CalVer using strftime [_(068e78c)_](https://github.com/robgonnella/releasaurus/commit/068e78c5a37a9fae56e88f2b6ffa9c20d36cca85) (Rob Gonnella) ([PR 390](https://github.com/robgonnella/releasaurus/pull/390))

# [1.2.3](https://github.com/robgonnella/releasaurus/compare/v1.2.2...v1.2.3) - 2026-10-03

### 🐛 Bug Fixes

- _(azure)_ use branchCompare query format for changelog links [_(ebc4347)_](https://github.com/robgonnella/releasaurus/commit/ebc4347dbb23579acef2c85361ca29b8cee4af5d) (Michal Dvořák) ([PR 387](https://github.com/robgonnella/releasaurus/pull/387))

### 📚 Documentation

- updates docs for installing [_(a8ff919)_](https://github.com/robgonnella/releasaurus/commit/a8ff9197640e54fe25076046409ee303489d9651) (Rob Gonnella)

# [1.2.2](https://github.com/robgonnella/releasaurus/compare/v1.2.1...v1.2.2) - 2026-09-18

### 🐛 Bug Fixes

- fixes issue with parsing deeply nested subgroups in repo url [_(c3e1e11)_](https://github.com/robgonnella/releasaurus/commit/c3e1e11789b385b6a223c74403675dc32af36a27) (Rob Gonnella) ([PR 384](https://github.com/robgonnella/releasaurus/pull/384))

# [1.2.1](https://github.com/robgonnella/releasaurus/compare/v1.2.0...v1.2.1) - 2026-09-16

### 🐛 Bug Fixes

- _(gitea)_ fixes issue with PR lookin up in gitea/forgejo [_(eb3da49)_](https://github.com/robgonnella/releasaurus/commit/eb3da4968c140515d65187b267e9711a4be97434) (Rob Gonnella) ([PR 381](https://github.com/robgonnella/releasaurus/pull/381))

- simplifies packaged binary archive tree [_(225013b)_](https://github.com/robgonnella/releasaurus/commit/225013bc66199ef246ca1b4ef9114e53d93c3749) (Rob Gonnella) ([PR 379](https://github.com/robgonnella/releasaurus/pull/379))

# [1.2.0](https://github.com/robgonnella/releasaurus/compare/v1.2.0-rc.1...v1.2.0) - 2026-09-01

### 🚀 Features

- adds ability to configure custom git user [_(940eec4)_](https://github.com/robgonnella/releasaurus/commit/940eec4d353ce8afa683a1de4d264c0a5566c855) (Rob Gonnella) ([PR 371](https://github.com/robgonnella/releasaurus/pull/371))

- adds support for prerelease flags in forge releases [_(c35c80a)_](https://github.com/robgonnella/releasaurus/commit/c35c80ab9404160f9e60c7055cc9eca4365e010f) (Rob Gonnella) ([PR 369](https://github.com/robgonnella/releasaurus/pull/369))

### 🐛 Bug Fixes

- fixes issue with package updaters [_(08ec419)_](https://github.com/robgonnella/releasaurus/commit/08ec4197fcc37a3ce707dc4229becc638bd77198) (Rob Gonnella) ([PR 376](https://github.com/robgonnella/releasaurus/pull/376))

- improves logging output when running in dry-run mode [_(cff0dfd)_](https://github.com/robgonnella/releasaurus/commit/cff0dfd3c55c3d4f31244ff49a8e8dd7804c8ede) (Rob Gonnella) ([PR 367](https://github.com/robgonnella/releasaurus/pull/367))

### 🚜 Refactor

- refactors config loading [_(b04b9f7)_](https://github.com/robgonnella/releasaurus/commit/b04b9f71e466653c8a4ad315ed756e1250f6a74b) (Rob Gonnella) ([PR 365](https://github.com/robgonnella/releasaurus/pull/365))

# [1.2.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v1.1.0...v1.2.0-rc.1) - 2026-08-26

### 🚀 Features

- adds ability to configure custom git user [_(940eec4)_](https://github.com/robgonnella/releasaurus/commit/940eec4d353ce8afa683a1de4d264c0a5566c855) (Rob Gonnella) ([PR 371](https://github.com/robgonnella/releasaurus/pull/371))

- adds support for prerelease flags in forge releases [_(c35c80a)_](https://github.com/robgonnella/releasaurus/commit/c35c80ab9404160f9e60c7055cc9eca4365e010f) (Rob Gonnella) ([PR 369](https://github.com/robgonnella/releasaurus/pull/369))

### 🐛 Bug Fixes

- improves logging output when running in dry-run mode [_(cff0dfd)_](https://github.com/robgonnella/releasaurus/commit/cff0dfd3c55c3d4f31244ff49a8e8dd7804c8ede) (Rob Gonnella) ([PR 367](https://github.com/robgonnella/releasaurus/pull/367))

### 🚜 Refactor

- refactors config loading [_(b04b9f7)_](https://github.com/robgonnella/releasaurus/commit/b04b9f71e466653c8a4ad315ed756e1250f6a74b) (Rob Gonnella) ([PR 365](https://github.com/robgonnella/releasaurus/pull/365))

# [1.1.0](https://github.com/robgonnella/releasaurus/compare/v1.0.0...v1.1.0) - 2026-08-11

### 🚀 Features

- adds confirmation dialog in cli for release-direct [_(4cdc4b2)_](https://github.com/robgonnella/releasaurus/commit/4cdc4b2634929ff9354e40c11c40287f5488ab14) (Rob Gonnella) ([PR 361](https://github.com/robgonnella/releasaurus/pull/361))

- adds option to run "one-shot" release [_(9132eab)_](https://github.com/robgonnella/releasaurus/commit/9132eabbe7104b40980c6485629957016bf51e98) (Rob Gonnella) ([PR 361](https://github.com/robgonnella/releasaurus/pull/361))

### 🐛 Bug Fixes

- restricts public API exposure to only what's necessary [_(93f68c7)_](https://github.com/robgonnella/releasaurus/commit/93f68c79a9f208999352a3fc5384d328168182cf) (Rob Gonnella) ([PR 363](https://github.com/robgonnella/releasaurus/pull/363))

- renames one-shot feature to release-direct [_(4a8fbf2)_](https://github.com/robgonnella/releasaurus/commit/4a8fbf2126901b9ca5c8080792d6f79bd00b2770) (Rob Gonnella) ([PR 361](https://github.com/robgonnella/releasaurus/pull/361))

- refactors updating logic to fix workspace handling [_(ffb7118)_](https://github.com/robgonnella/releasaurus/commit/ffb711823aaf5b057bd4d2385681435166770a36) (Rob Gonnella) ([PR 361](https://github.com/robgonnella/releasaurus/pull/361))

- makes package processor reusable [_(85c6a5b)_](https://github.com/robgonnella/releasaurus/commit/85c6a5b12d5e1286ee8c9cb58d4d682aa2add6b8) (Rob Gonnella) ([PR 361](https://github.com/robgonnella/releasaurus/pull/361))

- guards against partial release [_(c668d18)_](https://github.com/robgonnella/releasaurus/commit/c668d185c659ebcc8ad2383f1a6fb339fc139038) (Rob Gonnella) ([PR 361](https://github.com/robgonnella/releasaurus/pull/361))

### 🚜 Refactor

- refactors how file changes are computed [_(643f123)_](https://github.com/robgonnella/releasaurus/commit/643f123178bf13934ba4b45cc8c63796c19292cc) (Rob Gonnella) ([PR 361](https://github.com/robgonnella/releasaurus/pull/361))

# [1.0.0](https://github.com/robgonnella/releasaurus/compare/v1.0.0-rc.3...v1.0.0) - 2026-07-31

### ❌ Breaking

[**breaking**]: fixes issues with misalignment of breaking group and versions [_(0b61864)_](https://github.com/robgonnella/releasaurus/commit/0b618648c201f070d70adf5f2554b0ac07c770dd) (Rob Gonnella) ([PR 358](https://github.com/robgonnella/releasaurus/pull/358))

> Additionally performs some cleanup around docs and testing and prepares
> project for major version release

> This commit fixes an issue where setting
> custom_major_increment_regex never affected grouping in the changelog.
> It now correctly marks a commit as "breaking" when the custom regex
> matches; however, this is technically a breaking change to previous
> changelog output, so marking as so here.

[**breaking**]: cli options now mirror new toml structure [_(e707d61)_](https://github.com/robgonnella/releasaurus/commit/e707d616fdbd6bf3e4a2524c8f185b586b7cbad9) (Rob Gonnella) ([PR 343](https://github.com/robgonnella/releasaurus/pull/343))

> --set-package prerelease paths now mirror the TOML
> layout. Replace <pkg>.prerelease.suffix with
> <pkg>.versioning.prerelease.suffix, and <pkg>.prerelease.strategy with
> <pkg>.versioning.prerelease.strategy.

[**breaking**]: improves how config is resolved [_(94191ce)_](https://github.com/robgonnella/releasaurus/commit/94191ce43c6f420b0e6e2c70c315c1a239267c5b) (Rob Gonnella) ([PR 343](https://github.com/robgonnella/releasaurus/pull/343))

> improves how config is resolved

[**breaking**]: adds support for custom parsers for commit groups [_(60a7587)_](https://github.com/robgonnella/releasaurus/commit/60a758788f17a00f7c29551079d779c5044a449e) (Rob Gonnella) ([PR 343](https://github.com/robgonnella/releasaurus/pull/343))

> Adds the ability for users to modify a set of named parsers and define
> a set of custom parsers. Each parser consists of a pattern, a title, a
> skip field, and an order field. When skip is true, any commits matching
> the pattern will be omitted from changelog and version calculation.
> Otherwise the commit will be considered for version calculation and will
> appear in the changelog grouped under the parser title with titles
> appearing in the order defined for each parser.

> The following changelog options have been deprecated
> in toml config in support of the new named_parsers and
> custom_parsers fields.
> - skip_ci
> - skip_chore
> - skip_doc
> - skip_test
> - skip_style
> - skip_refactor
> - skip_perf
> - skip_revert
> - skip_miscellaneous
> Additionally, this commit reorganizes the toml config a bit to better
> support package-level config for changelog and versioning. Also
> repository specific config is now under a "repository" header, and
> default options for package releases are under a "defaults" header.
> Users can now customize changelog and versioning configuration at the
> package level for more flexibility in monorepos. Versioning config is
> broken out into a separate structure to differentiate options that
> affect versioning as opposed to those that only relate to display in the
> changelog.

[**breaking**]: drops support for legacy metadata [_(c68cbde)_](https://github.com/robgonnella/releasaurus/commit/c68cbde6f03133ab6acf7408d1762e117a02b33d) (Rob Gonnella)

> removes support for legacy metadata format

[**breaking**]: drops support for legacy labels [_(1d92efb)_](https://github.com/robgonnella/releasaurus/commit/1d92efb418feee07cc09bfa102ae28972ccf4929) (Rob Gonnella)

> removes support old legacy pending labels

### 🚀 Features

- adds options to include related PRs for commits [_(6867367)_](https://github.com/robgonnella/releasaurus/commit/6867367174220730fd3ab48192a22fcdbf56ecec) (Rob Gonnella) ([PR 353](https://github.com/robgonnella/releasaurus/pull/353))

- adds templates for commit messages and pr titles [_(8c9807c)_](https://github.com/robgonnella/releasaurus/commit/8c9807cbeea23105b19bf8e622b058de57b7b9af) (Rob Gonnella) ([PR 351](https://github.com/robgonnella/releasaurus/pull/351))

- adds new versioning types and strategies [_(427a2aa)_](https://github.com/robgonnella/releasaurus/commit/427a2aaaab3a1b2ee04224416479aca46628753d) (Rob Gonnella) ([PR 329](https://github.com/robgonnella/releasaurus/pull/329))

### 🐛 Bug Fixes

- fixes the formatting of commit body and breaking description [_(8c68195)_](https://github.com/robgonnella/releasaurus/commit/8c6819578e5ca9867220d4f77630afdb5f6528f6) (Rob Gonnella) ([PR 360](https://github.com/robgonnella/releasaurus/pull/360))

# [1.0.0-rc.3](https://github.com/robgonnella/releasaurus/compare/v1.0.0-rc.2...v1.0.0-rc.3) - 2026-07-30

### 🚀 Features

- adds options to include related PRs for commits [_(6867367)_](https://github.com/robgonnella/releasaurus/commit/6867367174220730fd3ab48192a22fcdbf56ecec) (Rob Gonnella) ([PR 353](https://github.com/robgonnella/releasaurus/pull/353))

# [1.0.0-rc.2](https://github.com/robgonnella/releasaurus/compare/v1.0.0-rc.1...v1.0.0-rc.2) - 2026-07-27

### 🚀 Features

- adds templates for commit messages and pr titles [_(8c9807c)_](https://github.com/robgonnella/releasaurus/commit/8c9807cbeea23105b19bf8e622b058de57b7b9af) (Rob Gonnella)

# [1.0.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v0.22.0...v1.0.0-rc.1) - 2026-07-26

### ❌ Breaking

[**breaking**]: cli options now mirror new toml structure [_(e707d61)_](https://github.com/robgonnella/releasaurus/commit/e707d616fdbd6bf3e4a2524c8f185b586b7cbad9) (Rob Gonnella)
> --set-package prerelease paths now mirror the TOML
layout. Replace <pkg>.prerelease.suffix with
<pkg>.versioning.prerelease.suffix, and <pkg>.prerelease.strategy with
<pkg>.versioning.prerelease.strategy.

[**breaking**]: improves how config is resolved [_(94191ce)_](https://github.com/robgonnella/releasaurus/commit/94191ce43c6f420b0e6e2c70c315c1a239267c5b) (Rob Gonnella)
> improves how config is resolved

[**breaking**]: adds support for custom parsers for commit groups [_(60a7587)_](https://github.com/robgonnella/releasaurus/commit/60a758788f17a00f7c29551079d779c5044a449e) (Rob Gonnella)
> Adds the ability for users to modify a set of named parsers and define
a set of custom parsers. Each parser consists of a pattern, a title, a
skip field, and an order field. When skip is true, any commits matching
the pattern will be omitted from changelog and version calculation.
Otherwise the commit will be considered for version calculation and will
appear in the changelog grouped under the parser title with titles
appearing in the order defined for each parser.
> The following changelog options have been deprecated
in toml config in support of the new named_parsers and
custom_parsers fields.
- skip_ci
- skip_chore
- skip_doc
- skip_test
- skip_style
- skip_refactor
- skip_perf
- skip_revert
- skip_miscellaneous
Additionally, this commit reorganizes the toml config a bit to better
support package-level config for changelog and versioning. Also
repository specific config is now under a "repository" header, and
default options for package releases are under a "defaults" header.
Users can now customize changelog and versioning configuration at the
package level for more flexibility in monorepos. Versioning config is
broken out into a separate structure to differentiate options that
affect versioning as opposed to those that only relate to display in the
changelog.

[**breaking**]: drops support for legacy metadata [_(c68cbde)_](https://github.com/robgonnella/releasaurus/commit/c68cbde6f03133ab6acf7408d1762e117a02b33d) (Rob Gonnella)
> removes support for legacy metadata format

[**breaking**]: drops support for legacy labels [_(1d92efb)_](https://github.com/robgonnella/releasaurus/commit/1d92efb418feee07cc09bfa102ae28972ccf4929) (Rob Gonnella)
> removes support old legacy pending labels

### 🚀 Features

- adds new versioning types and strategies [_(427a2aa)_](https://github.com/robgonnella/releasaurus/commit/427a2aaaab3a1b2ee04224416479aca46628753d) (Rob Gonnella)

# [0.22.0](https://github.com/robgonnella/releasaurus/compare/v0.21.0...v0.22.0) - 2026-07-16

### 🚀 Features

- _(forgejo)_ force push release branch [_(13f1fb2)_](https://github.com/robgonnella/releasaurus/commit/13f1fb2ad0373779b0c3e5688ff1886f60b91996) (Rob Gonnella)

# [0.21.0](https://github.com/robgonnella/releasaurus/compare/v0.21.0-rc.3...v0.21.0) - 2026-07-01

### 🚀 Features

- add configurable config path [_(10a7b17)_](https://github.com/robgonnella/releasaurus/commit/10a7b1761d768140cecacb5f9104549ea3e5e94c) (astrelion)

- support token env vars prefixed with RELEASAURUS_ [_(05ebf75)_](https://github.com/robgonnella/releasaurus/commit/05ebf75a7d0e1d13076d8a86323e4793169d0d2f) (Rob Gonnella)

### 🐛 Bug Fixes

- Ignore invalid semver tags for local repos [_(8898548)_](https://github.com/robgonnella/releasaurus/commit/88985482d3e29b16610c574222b37f226c0b2e54) (astrelion)

- return error when custom config not found [_(6d1c9a4)_](https://github.com/robgonnella/releasaurus/commit/6d1c9a473914b9723c5bd1244c0ff7204d44ae09) (astrelion)

- use deref [_(4b2c739)_](https://github.com/robgonnella/releasaurus/commit/4b2c73963f40beb31cb07099f3f6556ad7f52700) (astrelion)

- force gpgsign to false in tests [_(a247628)_](https://github.com/robgonnella/releasaurus/commit/a247628c9053052d882507f96b0beebbe10a963b) (astrelion)

- fixes issue in gitea is_ancestor_of_branch check [_(812c281)_](https://github.com/robgonnella/releasaurus/commit/812c2813acfca59cd7a8a0f81ff091c8136fa7e0) (Rob Gonnella)

- fixes issue with using --local-path [_(8a19d2d)_](https://github.com/robgonnella/releasaurus/commit/8a19d2d579c05df0e37d5ec676eb79e9bcdb6c55) (Rob Gonnella)

- only filter Gitea release PRs by labels that exist [_(fabd951)_](https://github.com/robgonnella/releasaurus/commit/fabd951beb09bba2267f090e98e2d1133d768a09) (Stephan Peijnik-Steinwender)

- fixes extra tailing new line at end of changelog [_(23bdbbc)_](https://github.com/robgonnella/releasaurus/commit/23bdbbcc4a7772b4f23f1eba6db280359a1729d0) (Rob Gonnella)

- remove trailing blank line from generated CHANGELOG [_(de31897)_](https://github.com/robgonnella/releasaurus/commit/de3189731a7a19fd8269ae16469a8e3a5c7fb305) (Nicholas Blair)

### ◀️ Revert

- reverts de31897 to fix changelog formatting [_(d4b09f0)_](https://github.com/robgonnella/releasaurus/commit/d4b09f00228cb605611e4f67fa702477856aa8d3) (Rob Gonnella)

### 🚜 Refactor

- refactors how release commits are omitted from releases [_(abf3e88)_](https://github.com/robgonnella/releasaurus/commit/abf3e88551bec81df880643c281628d9ef90f940) (Rob Gonnella)

### 📚 Documentation

- add config options to docs [_(7520a61)_](https://github.com/robgonnella/releasaurus/commit/7520a615f03e47b1afecc67d95eef33384de5894) (astrelion)

- updates documentation for gitea/forgejo action issue [_(e2d36af)_](https://github.com/robgonnella/releasaurus/commit/e2d36afd93c5150af750ef8187e7b4f9e1743c5e) (Rob Gonnella)

### 🧪 Testing

- add custom config path tests [_(b562cc9)_](https://github.com/robgonnella/releasaurus/commit/b562cc9e900d7cc30294bdd617f4be3c78fedb89) (astrelion)

# [0.21.0-rc.3](https://github.com/robgonnella/releasaurus/compare/v0.21.0-rc.2...v0.21.0-rc.3) - 2026-06-25

### 🐛 Bug Fixes

- Ignore invalid semver tags for local repos [_(8898548)_](https://github.com/robgonnella/releasaurus/commit/88985482d3e29b16610c574222b37f226c0b2e54) (astrelion)

# [0.21.0-rc.2](https://github.com/robgonnella/releasaurus/compare/v0.21.0-rc.1...v0.21.0-rc.2) - 2026-06-20

### 🚀 Features

- add configurable config path [_(10a7b17)_](https://github.com/robgonnella/releasaurus/commit/10a7b1761d768140cecacb5f9104549ea3e5e94c) (astrelion)

### 🐛 Bug Fixes

- return error when custom config not found [_(6d1c9a4)_](https://github.com/robgonnella/releasaurus/commit/6d1c9a473914b9723c5bd1244c0ff7204d44ae09) (astrelion)

- use deref [_(4b2c739)_](https://github.com/robgonnella/releasaurus/commit/4b2c73963f40beb31cb07099f3f6556ad7f52700) (astrelion)

- force gpgsign to false in tests [_(a247628)_](https://github.com/robgonnella/releasaurus/commit/a247628c9053052d882507f96b0beebbe10a963b) (astrelion)

### 📚 Documentation

- add config options to docs [_(7520a61)_](https://github.com/robgonnella/releasaurus/commit/7520a615f03e47b1afecc67d95eef33384de5894) (astrelion)

### 🧪 Testing

- add custom config path tests [_(b562cc9)_](https://github.com/robgonnella/releasaurus/commit/b562cc9e900d7cc30294bdd617f4be3c78fedb89) (astrelion)

# [0.21.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v0.20.5...v0.21.0-rc.1) - 2026-06-18

### 🚀 Features

- support token env vars prefixed with RELEASAURUS_ [_(05ebf75)_](https://github.com/robgonnella/releasaurus/commit/05ebf75a7d0e1d13076d8a86323e4793169d0d2f) (Rob Gonnella)

### 🐛 Bug Fixes

- fixes issue in gitea is_ancestor_of_branch check [_(812c281)_](https://github.com/robgonnella/releasaurus/commit/812c2813acfca59cd7a8a0f81ff091c8136fa7e0) (Rob Gonnella)

- fixes issue with using --local-path [_(8a19d2d)_](https://github.com/robgonnella/releasaurus/commit/8a19d2d579c05df0e37d5ec676eb79e9bcdb6c55) (Rob Gonnella)

- only filter Gitea release PRs by labels that exist [_(fabd951)_](https://github.com/robgonnella/releasaurus/commit/fabd951beb09bba2267f090e98e2d1133d768a09) (Stephan Peijnik-Steinwender)

- fixes extra tailing new line at end of changelog [_(23bdbbc)_](https://github.com/robgonnella/releasaurus/commit/23bdbbcc4a7772b4f23f1eba6db280359a1729d0) (Rob Gonnella)

- remove trailing blank line from generated CHANGELOG [_(de31897)_](https://github.com/robgonnella/releasaurus/commit/de3189731a7a19fd8269ae16469a8e3a5c7fb305) (Nicholas Blair)

### ◀️ Revert

- reverts de31897 to fix changelog formatting [_(d4b09f0)_](https://github.com/robgonnella/releasaurus/commit/d4b09f00228cb605611e4f67fa702477856aa8d3) (Rob Gonnella)

### 📚 Documentation

- updates documentation for gitea/forgejo action issue [_(e2d36af)_](https://github.com/robgonnella/releasaurus/commit/e2d36afd93c5150af750ef8187e7b4f9e1743c5e) (Rob Gonnella)

# [0.20.5](https://github.com/robgonnella/releasaurus/compare/v0.20.4...v0.20.5) - 2026-06-11

### 🐛 Bug Fixes

- fixes issue with sha_compare_links and release timestamps [_(06bae82)_](https://github.com/robgonnella/releasaurus/commit/06bae82810684d12017efa759a347a6ebde5cc85) (Rob Gonnella)

### 📚 Documentation

- improves visibility for required token scopes [_(787fac2)_](https://github.com/robgonnella/releasaurus/commit/787fac2b9eb576d8f86e0ad4c751d385dc727118) (Rob Gonnella)

# [0.20.4](https://github.com/robgonnella/releasaurus/compare/v0.20.3...v0.20.4) - 2026-06-07

### 🐛 Bug Fixes

- fixes issue with publish github action [_(d218bba)_](https://github.com/robgonnella/releasaurus/commit/d218bbaec232a11178709506801cea073b48bf2f) (Rob Gonnella)

- fixes github/gitea/forgejo action [_(bb999e3)_](https://github.com/robgonnella/releasaurus/commit/bb999e3b2e4e116bb600a355ce997ca091d8315a) (Rob Gonnella)

# [0.20.3](https://github.com/robgonnella/releasaurus/compare/v0.20.2...v0.20.3) - 2026-06-07

### 🐛 Bug Fixes

- another docker-publishing job fix [_(58fa3c3)_](https://github.com/robgonnella/releasaurus/commit/58fa3c39c4eae8af5eae68d91a346cbef166b8f2) (Rob Gonnella)

# [0.20.2](https://github.com/robgonnella/releasaurus/compare/v0.20.1...v0.20.2) - 2026-06-07

### 🐛 Bug Fixes

- fixes issue with publishing docker images [_(b05565e)_](https://github.com/robgonnella/releasaurus/commit/b05565e8502bb8de01fa413220b2d1ef8ff2c50d) (Rob Gonnella)

# [0.20.1](https://github.com/robgonnella/releasaurus/compare/v0.20.0...v0.20.1) - 2026-06-07

### 🐛 Bug Fixes

- fixes github/gitea/forgejo action [_(d866932)_](https://github.com/robgonnella/releasaurus/commit/d866932e3fce463cf5a7ed7c915f2d6bba3399ea) (Rob Gonnella)

# [0.20.0](https://github.com/robgonnella/releasaurus/compare/v0.20.0-rc.3...v0.20.0) - 2026-06-07

### 🚀 Features

- adds explicit support for forgejo [_(12438cd)_](https://github.com/robgonnella/releasaurus/commit/12438cd74662a362809a212e42a5b3de3d7ddb52) (Rob Gonnella)

- _(azure)_ adds experimental support for azure devops [_(1a27e65)_](https://github.com/robgonnella/releasaurus/commit/1a27e6559efa0ac49ebc1b65ee75cf336265df48) (Michal Dvořák)

- _(cli)_ auto-infer forge from repo URL for cloud hosts [_(246652a)_](https://github.com/robgonnella/releasaurus/commit/246652af4b38de40d352e6bed15bb1daa34c0c14) (Michal Dvořák)

- _(cli)_ support env vars for forge, repo, and local-path flags [_(d3207f7)_](https://github.com/robgonnella/releasaurus/commit/d3207f77d8488ed9a067fed227807e0181dcb72d) (Michal Dvořák)

- _(azure)_ support OAuth bearer tokens alongside PATs [_(4753a37)_](https://github.com/robgonnella/releasaurus/commit/4753a37d737a10e9c23ed24f15ebea672331504f) (Michal Dvořák)

### 🐛 Bug Fixes

- _(gitea)_ updates gitea types to match latest api [_(a6a2b5e)_](https://github.com/robgonnella/releasaurus/commit/a6a2b5ead4638c601dec147795b91c78d415c5fa) (Rob Gonnella)

- fixes forgejo implementations [_(5d81b3a)_](https://github.com/robgonnella/releasaurus/commit/5d81b3acead37cddc2b31984dd247469cbb52fdf) (Rob Gonnella)

- removes option to skip release commits [_(09a3006)_](https://github.com/robgonnella/releasaurus/commit/09a3006801dd58e5800c6144ae39557700d7af4c) (Rob Gonnella)

- fixes issue with creating release branch in forgejo [_(ebb6dc8)_](https://github.com/robgonnella/releasaurus/commit/ebb6dc815a5984850c3c41d5d6d40d4851d3c882) (Rob Gonnella)

- _(forgejo)_ fixes issue with deleting release branch in forgejo [_(99ceb60)_](https://github.com/robgonnella/releasaurus/commit/99ceb60735ad76daeb8fbc28a94d6b2e15b2fb3c) (Rob Gonnella)

- _(azure)_ surface API errors and document release branch permission [_(c846151)_](https://github.com/robgonnella/releasaurus/commit/c846151b1787a01220d6cbe5024b26112492807b) (Michal Dvořák)

- _(azure)_ surface actionable error on non-JSON responses [_(e1f1258)_](https://github.com/robgonnella/releasaurus/commit/e1f1258600cfd4c343b6529f21cbee610bdc6976) (Michal Dvořák)

- _(azure)_ never treat URL username as a token [_(729e8d9)_](https://github.com/robgonnella/releasaurus/commit/729e8d9d61e1a1af8e13c2a32301068205d2bb4d) (Michal Dvořák)

- _(gitea)_ fixes issue with getting existing file shas [_(0bc85f0)_](https://github.com/robgonnella/releasaurus/commit/0bc85f01b00c2d608bcb490f10074b0ea8765934) (Rob Gonnella)

- fixes issue with missing user-agent header [_(bc8d495)_](https://github.com/robgonnella/releasaurus/commit/bc8d495f388158e794a81dcd18af355366e2ba67) (Rob Gonnella)

### 📚 Documentation

- run gitlab release then release-pr in one sequential job [_(88c2cc6)_](https://github.com/robgonnella/releasaurus/commit/88c2cc64f370e306954915712cd1676d05f1d9a4) (nblair2)

- updates azure docs for command order [_(437a0d5)_](https://github.com/robgonnella/releasaurus/commit/437a0d5373cc3dce83eb2ff24d46646a8e2bcd93) (Rob Gonnella)

- streamlines documentation [_(4b39ca5)_](https://github.com/robgonnella/releasaurus/commit/4b39ca5b4a610f9f17f43c3a35f351a0add5d65a) (Rob Gonnella)

# [0.20.0-rc.3](https://github.com/robgonnella/releasaurus/compare/v0.20.0-rc.2...v0.20.0-rc.3) - 2026-05-24

### 🐛 Bug Fixes

- _(gitea)_ fixes issue with getting existing file shas [_(0bc85f0)_](https://github.com/robgonnella/releasaurus/commit/0bc85f01b00c2d608bcb490f10074b0ea8765934) (Rob Gonnella)

- _(azure)_ never treat URL username as a token [_(729e8d9)_](https://github.com/robgonnella/releasaurus/commit/729e8d9d61e1a1af8e13c2a32301068205d2bb4d) (Michal Dvořák)

# [0.20.0-rc.2](https://github.com/robgonnella/releasaurus/compare/v0.20.0-rc.1...v0.20.0-rc.2) - 2026-05-18

### 🚀 Features

- _(azure)_ support OAuth bearer tokens alongside PATs [_(4753a37)_](https://github.com/robgonnella/releasaurus/commit/4753a37d737a10e9c23ed24f15ebea672331504f) (Michal Dvořák)

- _(cli)_ auto-infer forge from repo URL for cloud hosts [_(246652a)_](https://github.com/robgonnella/releasaurus/commit/246652af4b38de40d352e6bed15bb1daa34c0c14) (Michal Dvořák)

- _(cli)_ support env vars for forge, repo, and local-path flags [_(d3207f7)_](https://github.com/robgonnella/releasaurus/commit/d3207f77d8488ed9a067fed227807e0181dcb72d) (Michal Dvořák)

### 🐛 Bug Fixes

- _(azure)_ surface actionable error on non-JSON responses [_(e1f1258)_](https://github.com/robgonnella/releasaurus/commit/e1f1258600cfd4c343b6529f21cbee610bdc6976) (Michal Dvořák)

- _(azure)_ surface API errors and document release branch permission [_(c846151)_](https://github.com/robgonnella/releasaurus/commit/c846151b1787a01220d6cbe5024b26112492807b) (Michal Dvořák)

# [0.20.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v0.19.0...v0.20.0-rc.1) - 2026-05-10

### 🚀 Features

- _(azure)_ adds experimental support for azure devops [_(1a27e65)_](https://github.com/robgonnella/releasaurus/commit/1a27e6559efa0ac49ebc1b65ee75cf336265df48) (Michal Dvořák)

- adds explicit support for forgejo [_(12438cd)_](https://github.com/robgonnella/releasaurus/commit/12438cd74662a362809a212e42a5b3de3d7ddb52) (Rob Gonnella)

### 🐛 Bug Fixes

- _(forgejo)_ fixes issue with deleting release branch in forgejo [_(99ceb60)_](https://github.com/robgonnella/releasaurus/commit/99ceb60735ad76daeb8fbc28a94d6b2e15b2fb3c) (Rob Gonnella)

- fixes issue with creating release branch in forgejo [_(ebb6dc8)_](https://github.com/robgonnella/releasaurus/commit/ebb6dc815a5984850c3c41d5d6d40d4851d3c882) (Rob Gonnella)

- removes option to skip release commits [_(09a3006)_](https://github.com/robgonnella/releasaurus/commit/09a3006801dd58e5800c6144ae39557700d7af4c) (Rob Gonnella)

- fixes forgejo implementations [_(5d81b3a)_](https://github.com/robgonnella/releasaurus/commit/5d81b3acead37cddc2b31984dd247469cbb52fdf) (Rob Gonnella)

- _(gitea)_ updates gitea types to match latest api [_(a6a2b5e)_](https://github.com/robgonnella/releasaurus/commit/a6a2b5ead4638c601dec147795b91c78d415c5fa) (Rob Gonnella)

# [0.19.0](https://github.com/robgonnella/releasaurus/compare/v0.19.0-rc.1...v0.19.0) - 2026-05-08

### 🚀 Features

- adds config option for tag search depth [_(2fd6156)_](https://github.com/robgonnella/releasaurus/commit/2fd6156b282f3c743b27ed4f8a0d462e622031e3) (Rob Gonnella)

### 🐛 Bug Fixes

- applies search depth features to local repo [_(d89d1e3)_](https://github.com/robgonnella/releasaurus/commit/d89d1e3718a407af0849f9d422c305ccdbb0feff) (Rob Gonnella)

- minor update to prerelease docs [_(4ab12a3)_](https://github.com/robgonnella/releasaurus/commit/4ab12a3da47df91b76fa66e89cc1b32d1bd3c219) (Rob Gonnella)

- _(gitlab)_ tag to squash commit [_(36ab4e3)_](https://github.com/robgonnella/releasaurus/commit/36ab4e3e05ef445394598f83ee709bfde30209f0) (nblair2)

- _(gitlab)_ paginate labels [_(c12c92e)_](https://github.com/robgonnella/releasaurus/commit/c12c92ea6f25e438954f06f9ebd7515401f5428d) (nblair2)

- addresses issues with getting labels in github and gitea [_(c7d3acc)_](https://github.com/robgonnella/releasaurus/commit/c7d3acc566372c46d6b828b838c223f64ca14ec6) (Rob Gonnella)

# [0.19.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v0.18.0...v0.19.0-rc.1) - 2026-04-24

### 🚀 Features

- adds config option for tag search depth [_(2fd6156)_](https://github.com/robgonnella/releasaurus/commit/2fd6156b282f3c743b27ed4f8a0d462e622031e3) (Rob Gonnella)

### 🐛 Bug Fixes

- applies search depth features to local repo [_(d89d1e3)_](https://github.com/robgonnella/releasaurus/commit/d89d1e3718a407af0849f9d422c305ccdbb0feff) (Rob Gonnella)

# [0.18.0](https://github.com/robgonnella/releasaurus/compare/v0.18.0-rc.3...v0.18.0) - 2026-04-22

### 🚀 Features

- _(gitea)_ force push release branch [_(18cb2a2)_](https://github.com/robgonnella/releasaurus/commit/18cb2a20296afd9858c6e6d31b36561d2043d0d9) (Rob Gonnella)

### 🐛 Bug Fixes

- adds missing readme for releasaurus-core crate [_(b8be218)_](https://github.com/robgonnella/releasaurus/commit/b8be218640475271dd8f8f45b12c38f6249900ab) (Rob Gonnella)

### 🚜 Refactor

- improves separation of concerns across modules [_(1c02081)_](https://github.com/robgonnella/releasaurus/commit/1c02081625126cdd6bbcb8e9daf5888d05ef8cf5) (Rob Gonnella)

# [0.18.0-rc.3](https://github.com/robgonnella/releasaurus/compare/v0.18.0-rc.2...v0.18.0-rc.3) - 2026-04-22

### 🐛 Bug Fixes

- adds missing readme for releasaurus-core crate [_(b8be218)_](https://github.com/robgonnella/releasaurus/commit/b8be218640475271dd8f8f45b12c38f6249900ab) (Rob Gonnella)

# [0.18.0-rc.2](https://github.com/robgonnella/releasaurus/compare/v0.18.0-rc.1...v0.18.0-rc.2) - 2026-04-21

### 🚜 Refactor

- improves separation of concerns across modules [_(1c02081)_](https://github.com/robgonnella/releasaurus/commit/1c02081625126cdd6bbcb8e9daf5888d05ef8cf5) (Rob Gonnella)

# [0.18.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v0.17.0...v0.18.0-rc.1) - 2026-04-19

### 🚀 Features

- _(gitea)_ force push release branch [_(18cb2a2)_](https://github.com/robgonnella/releasaurus/commit/18cb2a20296afd9858c6e6d31b36561d2043d0d9) (Rob Gonnella)

# [0.17.0](https://github.com/robgonnella/releasaurus/compare/v0.17.0-rc.2...v0.17.0) - 2026-04-17

### 🚀 Features

- adds support for gitlab scoped labels [_(4f334f8)_](https://github.com/robgonnella/releasaurus/commit/4f334f8a02e68aaa96c71907deddc0d394b01728) (Rob Gonnella)

- adds the ability to aggregate changelogs for prereleases [_(29d4829)_](https://github.com/robgonnella/releasaurus/commit/29d4829ce87751c97e6ddf79202da095ff0d9432) (Rob Gonnella)

- add missing commit type skips and use a lookup table instead of multiple if structures [_(b59c68d)_](https://github.com/robgonnella/releasaurus/commit/b59c68d02b439b821f36ae52df2a160245e00c0f) (Jasper Vaneessen)

- PR body edits are reflected in release notes [_(3097131)_](https://github.com/robgonnella/releasaurus/commit/309713157986a50b74352b2ec41cdecf6e9fa8aa) (Rob Gonnella)

### 🐛 Bug Fixes

- address issues with tag ordering when analyzing [_(1de730f)_](https://github.com/robgonnella/releasaurus/commit/1de730f836882bf344a5564667ed1a91f3da77c0) (Rob Gonnella)

- minor updates to new skip commit types [_(873dbe5)_](https://github.com/robgonnella/releasaurus/commit/873dbe58d0194f047ab764ea400fb850c1d363ab) (Rob Gonnella)

- fixes issues resulting from refactor to RepoUrl [_(57d3523)_](https://github.com/robgonnella/releasaurus/commit/57d3523670a6592d33859c302fd550fe49e9e9ce) (Rob Gonnella)

### 📚 Documentation

- improves contributing docs [_(6176318)_](https://github.com/robgonnella/releasaurus/commit/6176318ed04fb2af37b7e7cc7344ff4713f2384b) (Rob Gonnella)

### 🧪 Testing

- add missing unit tests [_(ab9edaa)_](https://github.com/robgonnella/releasaurus/commit/ab9edaa357801d68edc204728cd052155b067fd1) (Jasper Vaneessen)

# [0.17.0-rc.2](https://github.com/robgonnella/releasaurus/compare/v0.17.0-rc.1...v0.17.0-rc.2) - 2026-04-07

### 🚀 Features

- PR body edits are reflected in release notes [_(3097131)_](https://github.com/robgonnella/releasaurus/commit/309713157986a50b74352b2ec41cdecf6e9fa8aa) (Rob Gonnella)

- add missing commit type skips and use a lookup table instead of multiple if structures [_(b59c68d)_](https://github.com/robgonnella/releasaurus/commit/b59c68d02b439b821f36ae52df2a160245e00c0f) (Jasper Vaneessen)

### 🐛 Bug Fixes

- fixes issues resulting from refactor to RepoUrl [_(57d3523)_](https://github.com/robgonnella/releasaurus/commit/57d3523670a6592d33859c302fd550fe49e9e9ce) (Rob Gonnella)

- minor updates to new skip commit types [_(873dbe5)_](https://github.com/robgonnella/releasaurus/commit/873dbe58d0194f047ab764ea400fb850c1d363ab) (Rob Gonnella)

### 🧪 Testing

- add missing unit tests [_(ab9edaa)_](https://github.com/robgonnella/releasaurus/commit/ab9edaa357801d68edc204728cd052155b067fd1) (Jasper Vaneessen)

# [0.17.0-rc.1](https://github.com/robgonnella/releasaurus/compare/v0.16.1...v0.17.0-rc.1) - 2026-04-02

### 🚀 Features

- adds the ability to aggregate changelogs for prereleases [_(29d4829)_](https://github.com/robgonnella/releasaurus/commit/29d4829ce87751c97e6ddf79202da095ff0d9432) (Rob Gonnella)

- adds support for gitlab scoped labels [_(4f334f8)_](https://github.com/robgonnella/releasaurus/commit/4f334f8a02e68aaa96c71907deddc0d394b01728) (Rob Gonnella)

### 🐛 Bug Fixes

- address issues with tag ordering when analyzing [_(1de730f)_](https://github.com/robgonnella/releasaurus/commit/1de730f836882bf344a5564667ed1a91f3da77c0) (Rob Gonnella)

# [0.16.1](https://github.com/robgonnella/releasaurus/compare/v0.16.0...v0.16.1) - 2026-03-28

### 🐛 Bug Fixes

- adds missing READMEs for each crate [_(c24694e)_](https://github.com/robgonnella/releasaurus/commit/c24694e641bab6d3c401066a67a212c0c7fc9439) (Rob Gonnella)

# [0.16.0](https://github.com/robgonnella/releasaurus/compare/v0.15.0...v0.16.0) - 2026-03-25

### 🚀 Features

- creates separate releasaurus-core crate [_(aeb117c)_](https://github.com/robgonnella/releasaurus/commit/aeb117c9365610b0cfd206dbee1146c5cef788d9) (Rob Gonnella)

### 🐛 Bug Fixes

- _(github)_ fixes issue with setting commit date [_(2a42ef3)_](https://github.com/robgonnella/releasaurus/commit/2a42ef3ec38cf907f7b2061a645b67b9df9439a8) (Rob Gonnella)

- _(github)_ fixes issue with setting commit author [_(dbd1f20)_](https://github.com/robgonnella/releasaurus/commit/dbd1f20cb7bb79a0739f6702ab761544f502bc2f) (Rob Gonnella)

- _(local forge)_ adds test for create_release_branch [_(bf2958b)_](https://github.com/robgonnella/releasaurus/commit/bf2958be132c2351b4232feda252c7d0229df7dc) (Rob Gonnella)

- _(local forge)_ adds missing get_release_by_tag implementation [_(077e26d)_](https://github.com/robgonnella/releasaurus/commit/077e26d5c0168f82f809aacedbf9af992cb7a4d0) (Rob Gonnella)

- _(local forge)_ fixes issue with creating branches [_(c409573)_](https://github.com/robgonnella/releasaurus/commit/c409573435c4e249853fddaf6f3a4c21e02cdf88) (Rob Gonnella)

- create parent directories before writing files in local_commit [_(305d743)_](https://github.com/robgonnella/releasaurus/commit/305d7430938cc75ed7eb0a6b2d712c4d79a66a6d) (Stephan Peijnik-Steinwender)

- add debug logging to local forge operations for diagnosing path issues [_(042d597)_](https://github.com/robgonnella/releasaurus/commit/042d597e7a99ccff205bebe3c52a925d946753fb) (Stephan Peijnik-Steinwender)

- restore HEAD to base branch after creating release branch [_(6e21cab)_](https://github.com/robgonnella/releasaurus/commit/6e21cab943aee46bf0620d7ed10a03d2b338b643) (Stephan Peijnik-Steinwender)

- handle missing files on first release and resolve paths via repo_path [_(d50cc47)_](https://github.com/robgonnella/releasaurus/commit/d50cc47665fa83570e1bd13b0ae8fcaac552be2f) (Stephan Peijnik-Steinwender)

- fixes issue in gitlab forge [_(b83f1d1)_](https://github.com/robgonnella/releasaurus/commit/b83f1d192972d4fb79bbdaa99dba0ec8cdb5a24e) (Rob Gonnella)

### 📚 Documentation

- updates README for viewing tip of main docs [_(990a30b)_](https://github.com/robgonnella/releasaurus/commit/990a30bd98d50ba0b48ec4810a6c0c8b2061862c) (Rob Gonnella)

# [0.15.0](https://github.com/robgonnella/releasaurus/compare/v0.14.0...v0.15.0) - 2026-03-13

### 🚀 Features

- support local git variant for all forges [_(05b1b20)_](https://github.com/robgonnella/releasaurus/commit/05b1b205e9f64a01eb1d6a537707ecb3d7dcc187) (Rob Gonnella)

### 🐛 Bug Fixes

- make GiteaIssue pull_request field optional [_(37955e7)_](https://github.com/robgonnella/releasaurus/commit/37955e71af6a57cda0cf27a47ecd5d45cdaab0d3) (Rob Gonnella)

- ensures tag is ancestor of target branch [_(f94b83f)_](https://github.com/robgonnella/releasaurus/commit/f94b83ffc4a762092be8c59329fe5284b3dc4a45) (Rob Gonnella)

### 🚜 Refactor

- reduces calls to fetch tags for packages [_(a2be2c6)_](https://github.com/robgonnella/releasaurus/commit/a2be2c61a2f68ebf07213f8396276870360d8f6c) (Rob Gonnella)

### 📚 Documentation

- documents gitea known limitation and workaround [_(3e9779f)_](https://github.com/robgonnella/releasaurus/commit/3e9779fa218d0a883a1239db95f41e1f196b5d8b) (Rob Gonnella)

- updates documentation on usage of hybrid mode in CI [_(cbf798a)_](https://github.com/robgonnella/releasaurus/commit/cbf798a81c63e3204657d62bde0630d6240d5a2c) (Rob Gonnella)

# [0.14.0](https://github.com/robgonnella/releasaurus/compare/v0.13.0...v0.14.0) - 2026-02-07

### 🚀 Features

- adds support for libs.versions.toml in java updater [_(97ce9bd)_](https://github.com/robgonnella/releasaurus/commit/97ce9bdf4888ba7442d62aac2b72dc90d85e2e31) (Rob Gonnella)

### 🐛 Bug Fixes

- loosen regex for matching release commits [_(499b72c)_](https://github.com/robgonnella/releasaurus/commit/499b72c751a7c910d6b49050a0944a5b73951449) (Rob Gonnella)

- fixes issue in gitlab forge for first release [_(cca35e1)_](https://github.com/robgonnella/releasaurus/commit/cca35e18cf98461210fdd54675891ca6787b9ff9) (Rob Gonnella)

- minor updates to config documentation [_(c24fdbc)_](https://github.com/robgonnella/releasaurus/commit/c24fdbcb626b2151c8a5fc6bdea15ed32b200aee) (Rob Gonnella)

- fixes issue in java updater [_(b66e4f5)_](https://github.com/robgonnella/releasaurus/commit/b66e4f5be8034dfa4fb3367fe2e1bd9505e60cf0) (Rob Gonnella)

### 🚜 Refactor

- improves performance of commit group parsing [_(0e8824d)_](https://github.com/robgonnella/releasaurus/commit/0e8824d92261c3d2d887682c480cee4a1e846800) (Rob Gonnella)

### 📚 Documentation

- minor updates to CI/CD docs for Gitlab [_(eb74b5a)_](https://github.com/robgonnella/releasaurus/commit/eb74b5a8745f16a560b1e1ded283bd0ef9255af9) (Rob Gonnella)

- fix gitlab ci/cd example [_(b948203)_](https://github.com/robgonnella/releasaurus/commit/b9482037461ef5eb0530cb0b043e6eb70aea14e7) (Rob Gonnella)

# [0.13.0](https://github.com/robgonnella/releasaurus/compare/v0.12.0...v0.13.0) - 2026-02-06

### 🚀 Features

- allows targeting specific packages in cli commands [_(8137b24)_](https://github.com/robgonnella/releasaurus/commit/8137b24ef40f053732e9f18cdbc188897b1b4fe2) (Rob Gonnella)

### 🐛 Bug Fixes

- fixes missing pending release guard in release-pr cmd [_(37c3b2b)_](https://github.com/robgonnella/releasaurus/commit/37c3b2b4ddf4f0ea28ca6ba843a3a67ebaceefa4) (Rob Gonnella)

# [0.12.0](https://github.com/robgonnella/releasaurus/compare/v0.11.0...v0.12.0) - 2026-01-25

### 🚀 Features

- adds golang updater [_(bb5d736)_](https://github.com/robgonnella/releasaurus/commit/bb5d736eb7c777d969567f6ba89237aac7e02290) (Rob Gonnella)

- adds support for comparison links [_(c5556da)_](https://github.com/robgonnella/releasaurus/commit/c5556da016037de5dc683740aa67e4f530702285) (Rob Gonnella)

- Adds support for php composer.lock file updates [_(ff05afa)_](https://github.com/robgonnella/releasaurus/commit/ff05afa67a3b310563f066fef3b08d4e25fffa5a) (Rob Gonnella)

### 🐛 Bug Fixes

- removes duplicate processing of additional manifest files [_(1866730)_](https://github.com/robgonnella/releasaurus/commit/18667309317df07db13d31deee54e92e4a1692cf) (Rob Gonnella)

- fixes bug in additional-manifest-files feature [_(f0bcc45)_](https://github.com/robgonnella/releasaurus/commit/f0bcc45bb0bab733b6d4975baa65d30f94076396) (Rob Gonnella)

### 🚜 Refactor

- uses Url type in appropriate areas [_(e8ea991)_](https://github.com/robgonnella/releasaurus/commit/e8ea991b66d8539b1d90cec220ed964ffd21da98) (Rob Gonnella)

- refactors forge instantiation [_(8b4fe52)_](https://github.com/robgonnella/releasaurus/commit/8b4fe5223e01febd4e9c07f3c1a45431026ec5a3) (Rob Gonnella)

- parses straight to GitUrl from cli [_(d3d377e)_](https://github.com/robgonnella/releasaurus/commit/d3d377ea0d0fa2397443b14563056b3d75998a14) (Rob Gonnella)

# [0.11.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.11.0) - 2026-01-22

### 🚀 Features

- allow overriding tag prefix from command line [_(77ecefc)_](https://github.com/robgonnella/releasaurus/commit/77ecefc714ba83e7391433e2bd02a3d00a7f8d14) (Rob Gonnella)

### 🐛 Bug Fixes

- fixes gitlab release link base urls [_(eca9aad)_](https://github.com/robgonnella/releasaurus/commit/eca9aad795058b3470e439752a326b71ef4470dc) (Rob Gonnella)

# [0.10.2](https://github.com/robgonnella/releasaurus/releases/tag/v0.10.2) - 2026-01-16

### 🐛 Bug Fixes

- fixes issue in tag searches [_(df2f10f)_](https://github.com/robgonnella/releasaurus/commit/df2f10f083b923e2db21bb17e532098ce555ae92) (Rob Gonnella)

# [0.10.1](https://github.com/robgonnella/releasaurus/releases/tag/v0.10.1) - 2026-01-16

### 🐛 Bug Fixes

- unify errors for getting open and merged release PRs [_(2520b6a)_](https://github.com/robgonnella/releasaurus/commit/2520b6aa6c240f76d35ae32e3c3850ca9c169d02) (Rob Gonnella)

- addresses pagination issues in forges [_(b2eb837)_](https://github.com/robgonnella/releasaurus/commit/b2eb8376330360e5b739f04660f285bbb46fed8d) (Rob Gonnella)

# [0.10.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.10.0) - 2026-01-06

### 🚀 Features

- adds command aliases [_(ab958f7)_](https://github.com/robgonnella/releasaurus/commit/ab958f74f1d65e740c7632985423fd9c04a87659) (Rob Gonnella)

- implements show notes feature [_(eed040c)_](https://github.com/robgonnella/releasaurus/commit/eed040c3cfebb4ec577385a20dc62a8160017df0) (Rob Gonnella)

- implements sub-package feature [_(eb3c8aa)_](https://github.com/robgonnella/releasaurus/commit/eb3c8aaa44e026f3f5d24cc023325e3fc836de4b) (Rob Gonnella)

### 🐛 Bug Fixes

- another fix for restricting show next-release to target package [_(80375b8)_](https://github.com/robgonnella/releasaurus/commit/80375b8193f67c4e4cbbb4f9bca4e37338381001) (Rob Gonnella)

- prevent fetching commits for all when target supplied [_(93986ec)_](https://github.com/robgonnella/releasaurus/commit/93986ec92f0292bb1297cd6bd25b3324ca7df517) (Rob Gonnella)

### 🚜 Refactor

- major refactor of repository structure [_(df3b73c)_](https://github.com/robgonnella/releasaurus/commit/df3b73c66968701141f4c4aaf11631e69c4aeba0) (Rob Gonnella)

# [0.9.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.9.0) - 2025-12-30

### 🚀 Features

- adds "show current-release" command [_(596cdbe)_](https://github.com/robgonnella/releasaurus/commit/596cdbe5c4229dd42ce3086ced1373a87adb571a) (Rob Gonnella)

- simplifies CI actions and components [_(b5efea2)_](https://github.com/robgonnella/releasaurus/commit/b5efea2e2de3feb2e74059b8a77b55ee65b23c99) (Rob Gonnella)

- support custom regex for additional manifests [_(06cd89d)_](https://github.com/robgonnella/releasaurus/commit/06cd89d706f4fd8038069c6d4cb19bd81b7eb217) (Rob Gonnella)

- adds skip_shas and reword features [_(e945142)_](https://github.com/robgonnella/releasaurus/commit/e945142646780d60090c1f6d01482e6bcf5e72af) (Rob Gonnella)

# [0.8.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.8.0) - 2025-12-20

### 🚀 Features

- implements prerelease cli overrides [_(7864e23)_](https://github.com/robgonnella/releasaurus/commit/7864e235127daf72b030ceb047219eca8c6269ab) (Rob Gonnella)

- implements start-next feature [_(b451611)_](https://github.com/robgonnella/releasaurus/commit/b451611f9eb2854728b446e806068c6f4758bbd6) (Rob Gonnella)

- implements "show release" command [_(ecb945a)_](https://github.com/robgonnella/releasaurus/commit/ecb945a221e3389a2e862ee69280919b3bc592cb) (Rob Gonnella)

- implements base_branch feature [_(8876a9c)_](https://github.com/robgonnella/releasaurus/commit/8876a9cdc2e60b435fd3c8b926c1b3e645a5be88) (Rob Gonnella)

### 🐛 Bug Fixes

- fixes issues with ci actions [_(b441fbb)_](https://github.com/robgonnella/releasaurus/commit/b441fbbf19cee52ae10ec638e1968dd170b75107) (Rob Gonnella)

- fixes default group sorting in generated changelog [_(68f8ec7)_](https://github.com/robgonnella/releasaurus/commit/68f8ec77e20ca35ace1a8ce735082b4f52ae912e) (Rob Gonnella)

- fixes bug in start-next command [_(b4a38d7)_](https://github.com/robgonnella/releasaurus/commit/b4a38d7e70c68af8a12a31d93aff9c71eb0f15fa) (Rob Gonnella)

- ensures correct base_branch is used in forge.create_release_branch [_(8974d3f)_](https://github.com/robgonnella/releasaurus/commit/8974d3f3c1c32e1743537fd854a1951bf004be58) (Rob Gonnella)

- fixes issues in base_branch implementation [_(dd950c0)_](https://github.com/robgonnella/releasaurus/commit/dd950c0508a6751abf957dd33e056b6e1ab7f194) (Rob Gonnella)

- addresses issue in gitlab forge `get_merged_release_pr` [_(baa75bd)_](https://github.com/robgonnella/releasaurus/commit/baa75bd5eb68746bbc679659b94c805465702576) (Rob Gonnella)

### 🚜 Refactor

- introduces FileLoader trait [_(434af51)_](https://github.com/robgonnella/releasaurus/commit/434af51ea859e9ad94c7f75838444dbb856f65ba) (Rob Gonnella)

- removes duplication of logs across forges [_(7a45e6e)_](https://github.com/robgonnella/releasaurus/commit/7a45e6eed040c7762d273e5168086875336df890) (Rob Gonnella)

- implements factory pattern for creating forges [_(9d488cd)_](https://github.com/robgonnella/releasaurus/commit/9d488cda2958847b4e2131d4a080f5d655494c6d) (Rob Gonnella)

- uses strategies architecture for next version [_(0be5f51)_](https://github.com/robgonnella/releasaurus/commit/0be5f51b01ba50f0cf32c51e1a8b4a4cf17d27d5) (Rob Gonnella)

- removes unnecessary derives of Clone trait [_(8adcda7)_](https://github.com/robgonnella/releasaurus/commit/8adcda76df1425ebc764e43b60e15aa2b41501e9) (Rob Gonnella)

- improves error handling with dedicated types [_(5005e0e)_](https://github.com/robgonnella/releasaurus/commit/5005e0e0653e9b3bb1b9e6e10b36e9d5f497a652) (Rob Gonnella)

- reduces code duplication in updaters [_(976b2b2)_](https://github.com/robgonnella/releasaurus/commit/976b2b2abf8784f773d3c0a2ac04d8fa8963bcb1) (Rob Gonnella)

### ⚡ Performance

- improves handling of updaters [_(bf531ef)_](https://github.com/robgonnella/releasaurus/commit/bf531ef0b9f957524034554dd00d8f2779446c5a) (Rob Gonnella)

- improves handling of RemoteConfig in forges [_(96b5b34)_](https://github.com/robgonnella/releasaurus/commit/96b5b34d37a3e8fdf46dfba9e2a3f7b5bf1bd0d5) (Rob Gonnella)

- improves string handling in forges [_(3f83aff)_](https://github.com/robgonnella/releasaurus/commit/3f83aff26fd761e8ce056129f4d208b2195244b4) (Rob Gonnella)

- improves performance by reducing cloning [_(b7fc8b9)_](https://github.com/robgonnella/releasaurus/commit/b7fc8b97dd523675d1367b110ec0e7a9520aa757) (Rob Gonnella)

### 📚 Documentation

- improves documentation [_(082a564)_](https://github.com/robgonnella/releasaurus/commit/082a564a81447b1a45d98ae54c21ad68172d0e65) (Rob Gonnella)

### 🧪 Testing

- adds integration tests for forges [_(5bc9812)_](https://github.com/robgonnella/releasaurus/commit/5bc98128f600682d2d7a1d635c066d938820832d) (Rob Gonnella)

# [0.7.1](https://github.com/robgonnella/releasaurus/releases/tag/v0.7.1) - 2025-12-07

### 🐛 Bug Fixes

- updates documentation for projected-release command [_(5c6c272)_](https://github.com/robgonnella/releasaurus/commit/5c6c272a7f1628611b00a0734d6983106c363f36) (Rob Gonnella)

- bump action versions [_(8f38d8f)_](https://github.com/robgonnella/releasaurus/commit/8f38d8f1b54b874095194c59cbadf0355fec4221) (Rob Gonnella)

# [0.7.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.7.0) - 2025-12-07

### 🚀 Features

- adds projected-release command [_(49241bf)_](https://github.com/robgonnella/releasaurus/commit/49241bf348b94d155cd9d4aa4a3dc4c77eccd06b) (Rob Gonnella)

### 🐛 Bug Fixes

- expose job_name input in gitlab parent workflow [_(d5f783a)_](https://github.com/robgonnella/releasaurus/commit/d5f783aec5c98c6555ac07ea94d33d0c2b9e1c35) (Rob Gonnella)

# [0.6.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.6.0) - 2025-12-06

### 🐛 Bug Fixes

- removes unnecessary log lines in gitea forge [_(0a3423d)_](https://github.com/robgonnella/releasaurus/commit/0a3423dd44aab7fcd15059db43d8ffa7dd4f7c14) (Rob Gonnella)

- fixes issue in github forge with finding open release PRs [_(f0bf56c)_](https://github.com/robgonnella/releasaurus/commit/f0bf56c7513659696eedbf01487828d4a41f534c) (Rob Gonnella)

### 🚀 Features

- add ability to specify job stage in gitlab components [_(f7d18f1)_](https://github.com/robgonnella/releasaurus/commit/f7d18f1762ab137b9eb064537c8bfeaf30168e9a) (Rob Gonnella)

# [0.5.2](https://github.com/robgonnella/releasaurus/releases/tag/v0.5.2) - 2025-12-05

### 🐛 Bug Fixes

- prevent logging manifest file content [_(09c69e8)_](https://github.com/robgonnella/releasaurus/commit/09c69e86e8b091fa6492ef94675bfb4c53b2ba15) (Rob Gonnella)

- bump forge client versions [_(98e8efe)_](https://github.com/robgonnella/releasaurus/commit/98e8efe22e09345a9181748e3b5fc69e8fcf1d58) (Rob Gonnella)

# [0.5.1](https://github.com/robgonnella/releasaurus/releases/tag/v0.5.1) - 2025-12-01

### 🐛 Bug Fixes

- fixes issue with additional_manifest_files feature [_(0e3ae29)_](https://api.github.com/repos/robgonnella/releasaurus/commits/0e3ae29c0655da6095176c65f4e6fb47fab94cb3) (Rob Gonnella)

# [0.5.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.5.0) - 2025-11-29

### 🚀 Features

- implements generic manifest version updates [_(49f6472)_](https://api.github.com/repos/robgonnella/releasaurus/commits/49f647237c34d8ab96f6434effa6435146f890ac) (Rob Gonnella)

### 🐛 Bug Fixes

- updates documentation to include binary install instructions [_(130bbd2)_](https://api.github.com/repos/robgonnella/releasaurus/commits/130bbd2f842203cd4b5127e5982171c8be375183) (Rob Gonnella)

# [0.4.13](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.13) - 2025-11-28

### 🐛 Bug Fixes

- fixes cargo binstall metadata [_(a42ad96)_](https://api.github.com/repos/robgonnella/releasaurus/commits/a42ad96451a96a309cbd0bc7a58c9ec4da244660) (Rob Gonnella)

# [0.4.12](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.12) - 2025-11-28

### 🐛 Bug Fixes

- exclude dev-scripts when building and publishing [_(2030c11)_](https://api.github.com/repos/robgonnella/releasaurus/commits/2030c11663c6337c00b4cdf6e0b361aee208e6af) (Rob Gonnella)

# [0.4.11](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.11) - 2025-11-28

### 🐛 Bug Fixes

- fixes issue with uploading artifacts to release [_(a4af60d)_](https://api.github.com/repos/robgonnella/releasaurus/commits/a4af60df671825ac49321d9fcdb298e55624f864) (Rob Gonnella)

# [0.4.10](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.10) - 2025-11-28

### 🐛 Bug Fixes

- another fix for publishing binaries [_(ca6ea74)_](https://api.github.com/repos/robgonnella/releasaurus/commits/ca6ea7428cf98cd9373212c40204f9ecf387fd3b) (Rob Gonnella)

# [0.4.9](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.9) - 2025-11-28

### 🐛 Bug Fixes

- uses cross-platform action for creating tar archives [_(8d60e22)_](https://api.github.com/repos/robgonnella/releasaurus/commits/8d60e221fa0b3c3c45e86f6f341f670dbc73caef) (Rob Gonnella)

# [0.4.8](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.8) - 2025-11-28

### 🐛 Bug Fixes

- fixes use of matrix var in packaging job [_(eff6c19)_](https://api.github.com/repos/robgonnella/releasaurus/commits/eff6c19ddcea89866554db6e480fbf936926428f) (Rob Gonnella)

- fixes issue with publishing binaries [_(1d14e5d)_](https://api.github.com/repos/robgonnella/releasaurus/commits/1d14e5d6b175bd002d47b34c301b72e394c96502) (Rob Gonnella)

# [0.4.7](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.7) - 2025-11-28

### 🐛 Bug Fixes

- improves publishing binaries to release [_(e2b5eb7)_](https://api.github.com/repos/robgonnella/releasaurus/commits/e2b5eb76f40ae4855c107f8b376edc9528cc1936) (Rob Gonnella)

# [0.4.6](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.6) - 2025-11-28

### 🐛 Bug Fixes

- fixes issue with building windows binary [_(ec9f6d2)_](https://api.github.com/repos/robgonnella/releasaurus/commits/ec9f6d285a19c91ee015f879656302e11f41beab) (Rob Gonnella)

- fixes docker build and bumps actions versions [_(34977ea)_](https://api.github.com/repos/robgonnella/releasaurus/commits/34977ea2e74ce5459cce6cd6c490ede0e9eef14d) (Rob Gonnella)

# [0.4.5](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.5) - 2025-11-28

### 🐛 Bug Fixes

- another fix for caching in pipeline [_(a106382)_](https://api.github.com/repos/robgonnella/releasaurus/commits/a10638266db5b1d79d2d15c80eb918c98a323d65) (Rob Gonnella)

- fixes asset names in releases [_(3e2dd32)_](https://api.github.com/repos/robgonnella/releasaurus/commits/3e2dd3262b11eabb8c14e2e81850b1b0319ab1a5) (Rob Gonnella)

- include statically linked openssl for cross compiling [_(76cfa02)_](https://api.github.com/repos/robgonnella/releasaurus/commits/76cfa02a1b0e4f960209874c87e2bf1658f1144c) (Rob Gonnella)

# [0.4.4](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.4) - 2025-11-28

### 🐛 Bug Fixes

- temporarily disable building windows binary [_(98fedff)_](https://api.github.com/repos/robgonnella/releasaurus/commits/98fedff656d25f0d9ace4959da2e47127eb2494c) (Rob Gonnella)

# [0.4.3](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.3) - 2025-11-28

### 🐛 Bug Fixes

- fixes matrix usage in pipeline binaries job [_(e06de41)_](https://api.github.com/repos/robgonnella/releasaurus/commits/e06de4121a1c741a62f4076353051d4efe1837a7) (Rob Gonnella)

# [0.4.2](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.2) - 2025-11-28

### 🐛 Bug Fixes

- another fix for building binaries in pipeline [_(5300607)_](https://api.github.com/repos/robgonnella/releasaurus/commits/5300607c0a5c34bdd077c8cd959c95ad5e536739) (Rob Gonnella)

# [0.4.1](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.1) - 2025-11-28

### 🐛 Bug Fixes

- fixes issue with building and publishing binaries [_(376a1ca)_](https://api.github.com/repos/robgonnella/releasaurus/commits/376a1cafb8a7e2583b57cb32fad5616e852da619) (Rob Gonnella)

# [0.4.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.4.0) - 2025-11-27

### 🚀 Features

- adds script to automate schema generation [_(be63344)_](https://api.github.com/repos/robgonnella/releasaurus/commits/be63344bc5fefdd3ff94a6af93f1bd3f8363e88a) (Rob Gonnella)

### 🐛 Bug Fixes

- improves the gitea get_commits implementation [_(7ef1238)_](https://api.github.com/repos/robgonnella/releasaurus/commits/7ef1238d526ce996d8122558c5d017ed6ae9d4e9) (Rob Gonnella)

- fixes issues with backfilling file list in gitlab forge [_(1ad6679)_](https://api.github.com/repos/robgonnella/releasaurus/commits/1ad6679b7c93a97a23d2e00d4631cfe262ac4c88) (Rob Gonnella)

# [0.3.12](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.12) - 2025-11-26

### 🐛 Bug Fixes

- fixes issue with getting commits in github forge [_(39d6fbf)_](https://github.com/robgonnella/releasaurus/commit/39d6fbf76fbb80c79dd6d8527e46e1917fa925f3) (Rob Gonnella)

# [0.3.11](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.11) - 2025-11-25

### 🐛 Bug Fixes

- another fix for github and gitea actions [_(be2bb83)_](https://github.com/robgonnella/releasaurus/commit/be2bb83dd16e05d4612ea8fe80d2435f834ce0de) (Rob Gonnella)

# [0.3.10](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.10) - 2025-11-25

### 🐛 Bug Fixes

- fixes gitea actions and prunes options [_(e5d1cf9)_](https://github.com/robgonnella/releasaurus/commit/e5d1cf90f28262e40f8e62e032035fbff4b3fb76) (Rob Gonnella)

# [0.3.9](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.9) - 2025-11-25

### 🐛 Bug Fixes

- final attempt to fix action gates [_(12a0560)_](https://github.com/robgonnella/releasaurus/commit/12a05600314bb5b48babe6b57f61b4843ee153e7) (Rob Gonnella)

# [0.3.8](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.8) - 2025-11-25

### 🐛 Bug Fixes

- another attempt at fixing action gates [_(fb8be23)_](https://github.com/robgonnella/releasaurus/commit/fb8be23dc4d24870dc4b8f860540b61b4fc11ea8) (Rob Gonnella)

# [0.3.7](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.7) - 2025-11-25

### 🐛 Bug Fixes

- fixes issue in github / gitea actions [_(ebc4be2)_](https://github.com/robgonnella/releasaurus/commit/ebc4be249b59e1b4446a9ab0e5e54ac727cc7558) (Rob Gonnella)

# [0.3.6](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.6) - 2025-11-24

### 🐛 Bug Fixes

- fixes issue with adding and reading metada to release PRs [_(48b6b42)_](https://github.com/robgonnella/releasaurus/commit/48b6b420b2212b6d05470448abf0762753e16a5c) (Rob Gonnella)

- fixes issues in release command [_(f0d527c)_](https://github.com/robgonnella/releasaurus/commit/f0d527cf8940a27e33a00b31d323b9b8abc38fef) (Rob Gonnella)

# [0.3.5](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.5) - 2025-11-24

### 🐛 Bug Fixes

- fixes debug inputs for github and gitea actions [_(7d100ca)_](https://github.com/robgonnella/releasaurus/commit/7d100ca2b6f54a3fd499836cd9cc5b649b757ceb) (Rob Gonnella)

# [0.3.4](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.4) - 2025-11-24

### 🐛 Bug Fixes

- fixes issue with parsing PR metadata [_(b29ad7c)_](https://github.com/robgonnella/releasaurus/commit/b29ad7c300418596e8fbbf1aa610044d8d4c542f) (Rob Gonnella)

# [0.3.3](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.3) - 2025-11-24

### 🐛 Bug Fixes

- fixes issues with github and gitea actions [_(b2c774e)_](https://github.com/robgonnella/releasaurus/commit/b2c774e0f55d40a01c1bcf988a0684ff680a96fb) (Rob Gonnella)

# [0.3.2](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.2) - 2025-11-24

### 🐛 Bug Fixes

- updates actions to latest versions [_(232aca1)_](https://github.com/robgonnella/releasaurus/commit/232aca116d03e0001e3cf6b14af3c785c4ba6b15) (Rob Gonnella)

# [0.3.1](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.1) - 2025-11-24

### 🐛 Bug Fixes

- fixes issues [_(0fffb0d)_](https://github.com/robgonnella/releasaurus/commit/0fffb0dd652a5ecc37eb2cc890f8e8c114e5c64a) (Rob Gonnella)

# [0.3.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.3.0) - 2025-09-18

### 🐛 Bug Fixes

- fixes issue in local forge [_(f54b0a3)_](https://github.com/robgonnella/releasaurus/commit/f54b0a32d7e3811cb6370b2e9f93266083c9671b) (Rob Gonnella)

- updates schema to add newly added properties [_(ca39fc5)_](https://github.com/robgonnella/releasaurus/commit/ca39fc5bed1e2b49e3fb7423a4b404eb68bf6d99) (Rob Gonnella)

- preserves formatting in ruby and java updaters [_(679d788)_](https://github.com/robgonnella/releasaurus/commit/679d7885ad75f932aed58fe68b3922443c2ae9d1) (Rob Gonnella)

- preserve indentation in python updaters [_(7536361)_](https://github.com/robgonnella/releasaurus/commit/75363619355de5a1804cf51c08316262e127906e) (Rob Gonnella)

- preserve formatting in json files [_(f756315)_](https://github.com/robgonnella/releasaurus/commit/f7563157aa3f5767dc8056e2af880fdbe9ebcd69) (Rob Gonnella)

- fixes issues with package path processing [_(4077adf)_](https://github.com/robgonnella/releasaurus/commit/4077adf37601a69dd12ab6ca3771a2526413c4a2) (Rob Gonnella)

- errors if release-pr is run before previous release has been tagged (#94) [_(9533e13)_](https://github.com/robgonnella/releasaurus/commit/9533e1368a63df979c5f9543ecbcf63904b3ad5b) (Rob Gonnella)

- fixes issue in release command [_(d49b893)_](https://github.com/robgonnella/releasaurus/commit/d49b89348587bf66262625a6b0ff45e3364b66ab) (Rob Gonnella)

- fixes issue in gitlab forge [_(8f6f9bf)_](https://github.com/robgonnella/releasaurus/commit/8f6f9bf7eff23efdab8d2497a449e0f8a33641d1) (Rob Gonnella)

- fixes issue in release command [_(7d39e13)_](https://github.com/robgonnella/releasaurus/commit/7d39e13625584fd78a91131b57a90a4616aad297) (Rob Gonnella)

- improves commit author display [_(5a8bcb2)_](https://github.com/robgonnella/releasaurus/commit/5a8bcb2fdaac533a2c9c5f14e46698e487b5f24b) (Rob Gonnella)

- another fix for release*type configuration [*(5956632)\_](https://github.com/robgonnella/releasaurus/commit/5956632d418d62b6b66705226b37ac0cfd10f58b) (Rob Gonnella)

- adds release*type and more logging [*(dd4fffe)\_](https://github.com/robgonnella/releasaurus/commit/dd4fffe50eaaa3fe18583e927c1775766b84de9c) (Rob Gonnella)

- fixes issue with generating changelog [_(3943d7c)_](https://github.com/robgonnella/releasaurus/commit/3943d7ce75a9808b79966d278195cb26b7375086) (Rob Gonnella)

- re-implements ruby updater [_(5d9b29c)_](https://github.com/robgonnella/releasaurus/commit/5d9b29c5cda6a72670f796f1fb1a3c8cd60d40d5) (Rob Gonnella)

- fixes issue with processing tag*prefix [*(12aa60c)\_](https://github.com/robgonnella/releasaurus/commit/12aa60c307e79226a05eb35470c07bcc1a1e2004) (Rob Gonnella)

### 📚 Documentation

- updates documentation [_(b69d155)_](https://github.com/robgonnella/releasaurus/commit/b69d155e4ff9243e58330ee8b9890d7dcd6a6a7f) (Rob Gonnella)

- updates contributing doc [_(828fb2c)_](https://github.com/robgonnella/releasaurus/commit/828fb2ce2ba219c163708eab536acb489cd008ce) (Rob Gonnella)

- updates documentation for additional*paths feature [*(1a59909)\_](https://github.com/robgonnella/releasaurus/commit/1a5990928be0e5b3507d60edf586d4d079e802e1) (Rob Gonnella)

- updates all documentation (#89) [_(ba48d6a)_](https://github.com/robgonnella/releasaurus/commit/ba48d6acf80d37161748b289ef72e885a950387f) (Rob Gonnella)

### 🚀 Features

- exposes VersionUpdater options in user facing config [_(f3598cc)_](https://github.com/robgonnella/releasaurus/commit/f3598cc75f206e62e1f16770075d3c9505c002f6) (Rob Gonnella)

- adds local repo forge for testing config changes [_(576fd54)_](https://github.com/robgonnella/releasaurus/commit/576fd54c3e4551a01da33468744c74c59e64acf6) (Rob Gonnella)

- implements dry-run option for commands [_(05c5d5b)_](https://github.com/robgonnella/releasaurus/commit/05c5d5bd7f285519d1d1e5b41847f2361f377895) (Rob Gonnella)

- adds github and gitea actions and gitlab-ci components [_(476f40a)_](https://github.com/robgonnella/releasaurus/commit/476f40a17ac69f4ef39ae7d04a92633f7e58dee9) (Rob Gonnella)

- adds new options to changelog config [_(bcd2c7b)_](https://github.com/robgonnella/releasaurus/commit/bcd2c7bcec5095486882a113a44c06b9c4cdda0f) (Rob Gonnella)

- implements additional*paths [*(11ed7ef)\_](https://github.com/robgonnella/releasaurus/commit/11ed7efde2cfc643a3c5d47725abea216d9bd38b) (Rob Gonnella)

- adds support for workspace*root config option (#96) [*(f44ede1)\_](https://github.com/robgonnella/releasaurus/commit/f44ede18d2f3dbebdc028f4be57f2aac217d1c6d) (Rob Gonnella)

- adds prerelease feature (#93) [_(52c8c48)_](https://github.com/robgonnella/releasaurus/commit/52c8c489b61e501d8d38571920e6e8499a787358) (Rob Gonnella)

- implements separate*pull_requests feature (#92) [*(891cb4e)\_](https://github.com/robgonnella/releasaurus/commit/891cb4e2722531d16daa6ddfd682eff806a92b98) (Rob Gonnella)

- add support for skipping some groups and including author (#90) [_(553c215)_](https://github.com/robgonnella/releasaurus/commit/553c215787b2af66b0d80cd4b45533fb6a380a2c) (Rob Gonnella)

- makes author name and email available in tera template [_(ea532fb)_](https://github.com/robgonnella/releasaurus/commit/ea532fb9cab140d91a28d40a48817d61fb33e222) (Rob Gonnella)

### ⏩ CI/CD

- use hard coded versions for github / gitea actions [_(42de0d8)_](https://github.com/robgonnella/releasaurus/commit/42de0d8063c01fd1701caa43783841f8bbb8f3f8) (Rob Gonnella)

- trying env.action*ref instead [*(72cf563)\_](https://github.com/robgonnella/releasaurus/commit/72cf563c598891182decbdccfb8bc3b4aad37da3) (Rob Gonnella)

- try to use env.GITHUB*ACTION_REF in github action [*(2bbbfaf)\_](https://github.com/robgonnella/releasaurus/commit/2bbbfaf7ce4cb108cda1d678317d89b74a240511) (Rob Gonnella)

- another test for github actions [_(c0273af)_](https://github.com/robgonnella/releasaurus/commit/c0273af95486fe86c672129c4d332f11a78dc911) (Rob Gonnella)

- use github.action*ref in github action [*(ae8f1f3)\_](https://github.com/robgonnella/releasaurus/commit/ae8f1f3fc6f19b5550a16a95f0b2aaca8d90f2e2) (Rob Gonnella)

- test different path for Dockerfile in github action [_(eb7c0dc)_](https://github.com/robgonnella/releasaurus/commit/eb7c0dcc48e4670f69daf87af8e97ab11b55a42f) (Rob Gonnella)

- temporarily use @main in github actions to test [_(8aa5d5a)_](https://github.com/robgonnella/releasaurus/commit/8aa5d5a02b4b80ea1a2cff387466313ce507f43f) (Rob Gonnella)

- removes unecessary checkout in release workflow [_(4283c7a)_](https://github.com/robgonnella/releasaurus/commit/4283c7af4bb51d97af3eacf7a5d8e12705369d38) (Rob Gonnella)

- another fix for syncing mirror repos [_(5568780)_](https://github.com/robgonnella/releasaurus/commit/556878095e0d0d72cf9513cb68fa56895b645218) (Rob Gonnella)

- fixes sync workflow [_(f169ec1)_](https://github.com/robgonnella/releasaurus/commit/f169ec1836f2329b162e4c6dc59bf94a4a365428) (Rob Gonnella)

- sets ssh-strict to false for mirror sync workflow [_(7e63372)_](https://github.com/robgonnella/releasaurus/commit/7e63372c469b69a61e7e67c23c5f30db537d11bc) (Rob Gonnella)

### 🧹 Chore

- sync gitlab and gitea mirrors [_(a5cc653)_](https://github.com/robgonnella/releasaurus/commit/a5cc65367a384f73b16798c342df1d2b6604abe3) (Rob Gonnella)

### 🚜 Refactor

- improves handling of tag timestamp parsing [_(1322f8f)_](https://github.com/robgonnella/releasaurus/commit/1322f8fb82b194ae302341ebb79e6cd3f6b8c0b4) (Rob Gonnella)

- refactors release command [_(d1366ce)_](https://github.com/robgonnella/releasaurus/commit/d1366cead792750b993b40fea75caa62aa9e34b2) (Rob Gonnella)

- set default*branch once at initialization of forge [*(95b4ff4)\_](https://github.com/robgonnella/releasaurus/commit/95b4ff40910e056e89fd1d667eb01fd4725eca7c) (Rob Gonnella)

- removes uses of unwrap and expect in live code [_(61552a2)_](https://github.com/robgonnella/releasaurus/commit/61552a2f23911353542ebff168c6cf5d9eb8582b) (Rob Gonnella)

- minor refactor to more idomatic rust conventions [_(0d3efb3)_](https://github.com/robgonnella/releasaurus/commit/0d3efb30518ce8b066146c4a1a68033e46236679) (Rob Gonnella)

- major refactor to updater processing logic [_(ad6af80)_](https://github.com/robgonnella/releasaurus/commit/ad6af80e6f47a8464e8a9203a4a06d35f7f13090) (Rob Gonnella)

- refactors ruby and php updaters [_(23336b7)_](https://github.com/robgonnella/releasaurus/commit/23336b7ef045959c2aac494bc6fe46cafb0461dc) (Rob Gonnella)

- refactors java updater [_(a60c009)_](https://github.com/robgonnella/releasaurus/commit/a60c0097b7bd2c3e1fa61678404dce409a81ca6f) (Rob Gonnella)

- updates commands to take mockable params [_(a9acf4a)_](https://github.com/robgonnella/releasaurus/commit/a9acf4a7d6d0c3f181ecc35dea33220326b10115) (Rob Gonnella)

- moves commit*search_depth to config [*(7a0e09a)\_](https://github.com/robgonnella/releasaurus/commit/7a0e09a88a0fe811c4ce848a0d0f9534ddb4fed0) (Rob Gonnella)

- implements tag*commit method for each forge [*(6e09e37)\_](https://github.com/robgonnella/releasaurus/commit/6e09e372d82349c827ec3e29001630ddf53dbbaf) (Rob Gonnella)

- implements updaters in new flow [_(7ac135e)_](https://github.com/robgonnella/releasaurus/commit/7ac135e973f6eee6a511ff596fb188628e47ebd3) (Rob Gonnella)

- partially implement new flow for gitea [_(accddf5)_](https://github.com/robgonnella/releasaurus/commit/accddf5aeba13c99d93dc93712f3898ccb1614d6) (Rob Gonnella)

- partial implementation of new forge flow [_(2133018)_](https://github.com/robgonnella/releasaurus/commit/213301896fddb2e447ce54b51cedd73e64dd1ca9) (Rob Gonnella)

- stub out trait method and refactor types [_(82aec90)_](https://github.com/robgonnella/releasaurus/commit/82aec90fbecdb08c3430cb5454e0049e6fe90b93) (Rob Gonnella)

- gets latest tag directly from forge (#87) [_(2b9b0ff)_](https://github.com/robgonnella/releasaurus/commit/2b9b0ff413338c702549630b922d96c9453ca3e0) (Rob Gonnella)

### 🧪 Testing

- adds additional unit tests to release.rs command [_(4f98ad2)_](https://github.com/robgonnella/releasaurus/commit/4f98ad2a9f20b129d0194e3db225a4da3aa69157) (Rob Gonnella)

- adds unit tests for framework.rs [_(4dae2f9)_](https://github.com/robgonnella/releasaurus/commit/4dae2f9482fb688002be7d6b86a7093a63eac43f) (Rob Gonnella)

- adds back unit tests for release*pr.rs [*(a5914bd)\_](https://github.com/robgonnella/releasaurus/commit/a5914bd86f7b3b32c7f4f10398d4119387df7036) (Rob Gonnella)

- adds basic smoke tests for each of the updater entrypoints [_(85095ac)_](https://github.com/robgonnella/releasaurus/commit/85095acc758bb909c2ba698bc94313cb4110141b) (Rob Gonnella)

- adds back rust updater unit tests [_(f2e2b23)_](https://github.com/robgonnella/releasaurus/commit/f2e2b23b33ae2429e7f77570ac7b80f6658b793a) (Rob Gonnella)

- adds back ruby updater unit tests [_(26637de)_](https://github.com/robgonnella/releasaurus/commit/26637de2161c34316b9c1aa3ea6e6182116789de) (Rob Gonnella)

- adds back python updater unit tests [_(efd2d45)_](https://github.com/robgonnella/releasaurus/commit/efd2d4587568c711681171f78ad88bedfb10abc3) (Rob Gonnella)

- adds back php updater unit tests [_(e64557c)_](https://github.com/robgonnella/releasaurus/commit/e64557c300c10701e1bbfb4614158979fc9268fb) (Rob Gonnella)

- adds back node updater unit tests [_(40d82c7)_](https://github.com/robgonnella/releasaurus/commit/40d82c7260e7435070696f5a071cc0020c2f90de) (Rob Gonnella)

- adds back java updater unit tests [_(147ae21)_](https://github.com/robgonnella/releasaurus/commit/147ae21641aa6a9a968117a30ab2b4cfc76695b0) (Rob Gonnella)

- implements integration / e2e tests for each forge [_(93918cc)_](https://github.com/robgonnella/releasaurus/commit/93918cca26af64985ec2af3c7a87b70440e7c66f) (Rob Gonnella)

- creates common test*helpers module [*(e2bc383)\_](https://github.com/robgonnella/releasaurus/commit/e2bc383c649701b739713708df989bf86746e092) (Rob Gonnella)

- adds unit tests for src/command/release.rs [_(d08a211)_](https://github.com/robgonnella/releasaurus/commit/d08a211c1b1e686d947492686550b1c0cafef58e) (Rob Gonnella)

- adds unit tests for src/command/release*pr.rs [*(e1d9e9e)\_](https://github.com/robgonnella/releasaurus/commit/e1d9e9e8883b9f4986b64c0d79b8b098d504e577) (Rob Gonnella)

- adds unit tests for src/analyzer.rs [_(c636411)_](https://github.com/robgonnella/releasaurus/commit/c63641123ad6053f227fd01c12cc4fb34d5bfe1f) (Rob Gonnella)

- adds unit tests for src/updater/manager.rs [_(53e6ba9)_](https://github.com/robgonnella/releasaurus/commit/53e6ba91a06a857fcdc81fdca8d25e1c5ed39aaf) (Rob Gonnella)

- adds manual mock for PackageUpdater trait [_(c342101)_](https://github.com/robgonnella/releasaurus/commit/c342101c830f7aabb0be3d484119b6ce758997fd) (Rob Gonnella)

- adds back test for rust updater [_(2a7c5c0)_](https://github.com/robgonnella/releasaurus/commit/2a7c5c05085262a9d4465e486ef60ddab69816a0) (Rob Gonnella)

- adds back tests for python updater [_(8138803)_](https://github.com/robgonnella/releasaurus/commit/81388033e811d9336731914c0c823593e01d021f) (Rob Gonnella)

- adds back tests for php updater [_(1ffa734)_](https://github.com/robgonnella/releasaurus/commit/1ffa7342635b366329ae723ef9ba6c8e061d7520) (Rob Gonnella)

- adds back tests for node updater [_(9ddfd8d)_](https://github.com/robgonnella/releasaurus/commit/9ddfd8dd4295fda1624267ae8f6c2661c48b34f6) (Rob Gonnella)

- adds back java updater tests [_(94a6364)_](https://github.com/robgonnella/releasaurus/commit/94a636481f2ad2a4d9cfe2d979203c935b0c7359) (Rob Gonnella)

- add mocks for forge traits [_(570ccd2)_](https://github.com/robgonnella/releasaurus/commit/570ccd23c0373b23c6a600a5656d05fb37811335) (Rob Gonnella)

- adds unit tests for src/forge/config.rs [_(57c1c2a)_](https://github.com/robgonnella/releasaurus/commit/57c1c2aead34cc44bc8f6367ed11b18e5e87210a) (Rob Gonnella)

- adds unit tests for analyzer/helpers.rs [_(f61b8cd)_](https://github.com/robgonnella/releasaurus/commit/f61b8cd9f1eab912e98b6668be284d02e210082e) (Rob Gonnella)

- adds unit tests for analyzer/commit.rs [_(81776ad)_](https://github.com/robgonnella/releasaurus/commit/81776ad42d3c121164a8451c5fc7b59bbf527837) (Rob Gonnella)

# [0.2.3](https://github.com/robgonnella/releasaurus/releases/tag/v0.2.3) - 2025-09-17

### 🐛 Bug Fixes

- handles headers / footers and note parsing more intelligently (#80) [_(dc33475a)_](https://github.com/robgonnella/releasaurus/commit/dc33475a43f2ff079643f53c42129a1136073406)

- cleanup extra spaces in changelog [_(cf5bba54)_](https://github.com/robgonnella/releasaurus/commit/cf5bba546ad36da06d5b80d40712f6e879e59357)

- strip extra lines when writing changelog [_(e9a672d1)_](https://github.com/robgonnella/releasaurus/commit/e9a672d1511c41d355c1ebb8d539808b10da701a)

- another fix for stripping extra space in changelog [_(293e5a45)_](https://github.com/robgonnella/releasaurus/commit/293e5a4526bd4ed8477c4e17abb4b80990ef2ccc)

- fixes issues in analyzer (#84) [_(666a1224)_](https://github.com/robgonnella/releasaurus/commit/666a12241401da5887a5a7c8139909356d834d84)

- fixes ordering of groups in tera output (#85) [_(5d68ecca)_](https://github.com/robgonnella/releasaurus/commit/5d68eccad45aab26b3baaf167db9bae4a80547bf)

### 🚜 Refactor

- minor refactor in analyzer [_(39c6d452)_](https://github.com/robgonnella/releasaurus/commit/39c6d45267d023cea445ba31cd4f84b27e7479a2)

- removes dependency on git-cliff-core (#83) [_(84d36e8a)_](https://github.com/robgonnella/releasaurus/commit/84d36e8a0ddca324181b3ccc7aa4452240bbb2c5)

### ⚙️ Miscellaneous Tasks

- Revert "fix: handles headers / footers and note parsing more intelligently (#80)" [_(faeee380)_](https://github.com/robgonnella/releasaurus/commit/faeee380903dc91f8e11cd3d311144f965f1d500)

# [0.2.2](https://github.com/robgonnella/releasaurus/releases/tag/v0.2.2) - 2025-09-11

### 🐛 Bug Fixes

- Fixes issue with Dockerfile and updates docs [_(28c2c797)_](https://github.com/robgonnella/releasaurus/commit/28c2c7971f4552ae27d87f816202dade950eed2f)

# [0.2.1](https://github.com/robgonnella/releasaurus/releases/tag/v0.2.1) - 2025-09-10

### 🐛 Bug Fixes

- Adds missing dependencies to docker build [_(86310337)_](https://github.com/robgonnella/releasaurus/commit/86310337aee8df9b65d41658e2c15b7e4ce8b73c)

# [0.2.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.2.0) - 2025-09-10

### 🚀 Features

- Adds option to configure clone depth (#74) [_(5c86f065)_](https://github.com/robgonnella/releasaurus/commit/5c86f06594e065fbbeb77efe22c69ab29c9d8c16)

### 🐛 Bug Fixes

- Skip chore and ci commits [_(61fa42b1)_](https://github.com/robgonnella/releasaurus/commit/61fa42b13b507901ea91ca651fe9456ead1def68)

# [0.1.1](https://github.com/robgonnella/releasaurus/releases/tag/v0.1.1) - 2025-09-10

### 🐛 Bug Fixes

- Adds repo url to mdbook [_(e5d45848)_](https://github.com/robgonnella/releasaurus/commit/e5d458487b571bc4821fc919d396266a7b49434f)

- Update homepage in Cargo.toml [_(9fb67c3b)_](https://github.com/robgonnella/releasaurus/commit/9fb67c3b0b344aff21969d34f7c909c10633f713)

- Fixes docker publish job [_(dacdc151)_](https://github.com/robgonnella/releasaurus/commit/dacdc15113ad14b540ce74334b769b917cd7ba63)

# [0.1.0](https://github.com/robgonnella/releasaurus/releases/tag/v0.1.0) - 2025-09-09

### 🚀 Features

- Initial release

## <!--releasaurus_footer_start-->

Generated by Releasaurus 🦕

<!--releasaurus_footer_end-->
