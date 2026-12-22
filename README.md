# extensions

home of some `ordinary` host extensions.

## setup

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

## making changes

```sh
## run anytime changes are made to the host/extensions
ordinary host build -p host -fv && ordinary host deploy -p host -lv

## run anytime changes are made to the app/functions
ordinary app build -p app -fv && ordinary app deploy -p app -lv

## if changes are made to app assets
ordinaryd app -p app
```

## running

```sh
ordinaryd host -p host
```