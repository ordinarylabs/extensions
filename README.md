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

make sure `ordinary` and `ordinaryd` are installed. run the following:

```sh
## run anytime changes are made to the host/extensions
ordinary host build -p host -fv && ordinary host deploy -p host -lv

## run anytime changes are made to the app/functions
ordinary app build -p app -fv && ordinary app deploy -p app -lv
```

## running

```sh
ordinaryd host -p host
```