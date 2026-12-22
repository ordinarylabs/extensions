// Copyright (C) 2026 The Ordinary Authors.
//
// SPDX-License-Identifier: BSD-3-Clause

use crate::ordinary::host::context::Ctx;
use crate::ordinary::host::types::{Body, Code, Metadata};
use crate::templates::AdminIndexHtmlTemplate;
use askama::Template;

const ADMIN_JS: &[u8] = include_bytes!("../templates/admin/main.js");
const ADMIN_CSS: &[u8] = include_bytes!("../templates/admin/styles.css");

pub fn get(ctx: &Ctx, perms: Option<&Vec<u8>>) -> Result<(Body, Code, Metadata), String> {
    match ctx.req().path().raw().as_str() {
        "/" | "/index" | "/index.html" => {
            if perms.is_none() {
                return Ok((
                    b"unauthorized".to_vec(),
                    401,
                    vec![("content-type".into(), "text/plain".into())],
                ));
            }

            let template = AdminIndexHtmlTemplate {
                ext_name: "shop",
                app_domain: &ctx.app().domain(),
            };

            let mut buf = vec![];
            template
                .write_into(&mut buf)
                .map_err(|err| err.to_string())?;

            Ok((buf, 200, vec![("content-type".into(), "text/html".into())]))
        }
        "/styles.css" => Ok((
            ADMIN_CSS.to_vec(),
            200,
            vec![
                ("content-type".into(), "text/css".into()),
                ("cross-origin-resource-policy".into(), "cross-origin".into()),
            ],
        )),
        "/main.js" => Ok((
            ADMIN_JS.to_vec(),
            200,
            vec![
                ("content-type".into(), "text/javascript".into()),
                ("access-control-allow-origin".into(), "null".into()),
                ("access-control-allow-credentials".into(), "true".into()),
            ],
        )),
        "/test.json" => Ok((
            br#"{"hi": "there"}"#.to_vec(),
            200,
            vec![("content-type".into(), "application/json".into())],
        )),
        _ => Ok((
            br"not found".to_vec(),
            404,
            vec![("content-type".into(), "text/plain".into())],
        )),
    }
}
