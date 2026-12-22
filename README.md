# EXTENSIONS

home of some `ordinary` host extensions.

[![made by hand](./made-by-hand.svg)](https://codeberg.org/ordinarylabs/Ordinary/src/branch/main/CONTRIBUTING.md#ai-policy)

## Setup

add the following rules to `/etc/hosts`:

```sh
127.0.0.1       app.ordinary.local
::1             app.ordinary.local
127.0.0.1       host.ordinary.local
::1             host.ordinary.local
```

make sure `ordinary` and `ordinaryd` are installed.

to initialize the host, run the following:

```sh
## follow the instructions to set up the root host account
ordinaryd init host.ordinary.local --password '$tR0nG3r!'

## build and deploy the initialized host, locally
ordinary host build -p host -fv && ordinary host deploy -p host -lv

## run the host
ordinaryd host -p host --swagger
```

use the root account to invite the app admin account:

```sh
## log in to the root account from the CLI
ordinary host accounts login https://host.ordinary.local:8443 -vv --host-domain host.ordinary.local --account root --password '$tR0nG3r!' --mfa 123456 --danger-accept-invalid-certs

## create an invite token
ordinary host accounts invite app.ordinary.local --account app --perms admin -vv --host-domain host.ordinary.local --danger-accept-invalid-certs
```

with the generated invite token enter creds to register at: <https://host.ordinary.local:8443/register>. save the QR and
recovery codes in a password manager.

## Making Changes

```sh
## run anytime changes are made to the host/extensions
ordinary host build -p host -fv && ordinary host deploy -p host -lv

## run anytime changes are made to the app/functions
ordinary app build -p app -fv && ordinary app deploy -p app -lv

## if changes are made to app assets
ordinaryd app -p app
```

## Running

```sh
ordinaryd host -p host
```

## Contributing

Ordinary is **open-source software** licensed under the **BSD-3-Clause**.
We welcome contributions and help from anyone who wants to improve the
project.

Please refer to our [
`CODE_OF_CONDUCT.md`](https://codeberg.org/ordinarylabs/code-of-conduct/src/branch/main/CODE_OF_CONDUCT.md)
and [`CONTRIBUTING.md`](https://codeberg.org/ordinarylabs/extensions/src/branch/main/CONTRIBUTING.md) as you're getting
started.

See also: our ['AI' policy](https://codeberg.org/ordinarylabs/extensions/src/branch/main/CONTRIBUTING.md#ai-policy).

_It is assumed that unless stated otherwise all submissions/contributions are licensed under the [
`BSD-3-Clause`](https://codeberg.org/ordinarylabs/Ordinary/src/branch/main/LICENSE)_

## Mirrors

These additional mirrors are provided for convenience in the case that the primary forge is down or some property
of your system expects that you primarily engage with a specific forge.

Currently, only the [Codeberg](https://codeberg.org/ordinarylabs/extensions) mirror is monitored for new issues and pull
requests.

- [Codeberg](https://codeberg.org/ordinarylabs/extensions)
- [tangled](https://tangled.org/ordinarylabs.tngl.sh/extensions)
- [GitLab](https://gitlab.com/ordinarylabs/extensions)
- [GitHub](https://github.com/ordinarylabs/extensions)

## Social

- Mastodon: <a rel="me" href="https://ordinary.so/@ordinary">@ordinary</a>

## License

Copyright 2026 The Ordinary Authors

Licensed under [`BSD-3-Clause`](https://codeberg.org/ordinarylabs/Ordinary/src/branch/main/LICENSE)

## Security

THIS CODE HAS NOT BEEN AUDITED OR REVIEWED. USE AT YOUR OWN RISK.

Refer to the [SECURITY.md](https://codeberg.org/ordinarylabs/extensions/src/branch/main/SECURITY.md).