// Copyright (C) 2026 The Ordinary Authors.
//
// SPDX-License-Identifier: BSD-3-Clause

#![warn(clippy::all, clippy::pedantic)]
#![expect(clippy::same_length_and_capacity)]

wit_bindgen::generate!({
    path: ".ordinary/shop/wit",
    world: "ordinary:function/component",
    generate_all,
});

use ordinary::host::context::Ctx;
use ordinary::host::types::{Body, Code, Metadata};

use exports::ordinary::guest::component::Guest;
use ordinary::guest::types::{Claims, Input, Output};

use ordinary::function::shop;
use ordinary::host::context::Method;

const SHOP_JSON: &str = include_str!("../shop.json");

struct Component;

impl Guest for Component {
    fn setup() -> Result<(), String> {
        let _ = shop::setup(SHOP_JSON)?;
        Ok(())
    }

    fn call(ctx: Ctx, _: Input, _: Option<Claims>) -> Result<(Output, Code, Metadata), String> {
        let req = ctx.req();

        let mut path = req.path().get("path").unwrap_or_default();
        path.insert(0, '/');

        shop::route(&shop::ShopRouteInput {
            path,
            method: match req.method() {
                Method::Get => "GET",
                Method::Post => "POST",
                _ => return Err("invalid method".into()),
            }
            .to_string(),
            body: req
                .body()
                .as_ref()
                .and_then(|b| str::from_utf8(b).ok())
                .unwrap_or("{}")
                .into(),
        })
    }

    fn render(
        _ctx: Ctx,
        res: Output,
        code: Code,
        metadata: Metadata,
    ) -> Result<(Body, Code, Metadata), String> {
        Ok((res, code, metadata))
    }
}

export!(Component);
