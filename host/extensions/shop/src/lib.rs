// Copyright (C) 2026 The Ordinary Authors.
//
// SPDX-License-Identifier: BSD-3-Clause

#![warn(clippy::all, clippy::pedantic)]
#![expect(clippy::same_length_and_capacity, clippy::missing_errors_doc)]

pub mod admin;
mod config;
pub mod handlers;
mod templates;

wit_bindgen::generate!({
    path: ".ordinary/shop/wit",
    world: "ordinary:extension/component",
    generate_all,
});

use crate::config::{Category, Product, Shop};
use crate::ordinary::guest::types::Void::Void;
use crate::ordinary::host::context::Method;
use exports::ordinary::guest::component::Guest;
use ordinary::guest;
use ordinary::host::context::Ctx;
use ordinary::host::types::{Body, Code, Metadata};
use parking_lot::RwLock;
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

static SITE_NAME: LazyLock<Arc<RwLock<String>>> =
    LazyLock::new(|| Arc::new(RwLock::new(String::new())));

static BASE_PATH: LazyLock<Arc<RwLock<String>>> =
    LazyLock::new(|| Arc::new(RwLock::new(String::new())));

static CATEGORIES: LazyLock<Arc<RwLock<Vec<Category>>>> =
    LazyLock::new(|| Arc::new(RwLock::new(vec![])));

static CATEGORIES_ROUTE_MAP: LazyLock<Arc<RwLock<BTreeMap<String, Category>>>> =
    LazyLock::new(|| Arc::new(RwLock::new(BTreeMap::new())));

static PRODUCTS_ROUTE_MAP: LazyLock<Arc<RwLock<BTreeMap<String, Product>>>> =
    LazyLock::new(|| Arc::new(RwLock::new(BTreeMap::new())));

struct Component;

impl Guest for Component {
    fn admin(ctx: Ctx, perms: Option<Vec<u8>>) -> Result<(Body, Code, Metadata), String> {
        match ctx.req().method() {
            Method::Get => admin::get(&ctx, perms.as_ref()),
            _ => Ok((
                b"not found".to_vec(),
                404,
                vec![("content-type".into(), "text/plain".into())],
            )),
        }
    }

    fn setup(
        config: guest::types::SetupInput,
    ) -> Result<(guest::types::SetupOutput, Code, Metadata), String> {
        let mut bytes = config.as_bytes().to_vec();
        let shop: Shop =
            simd_json::from_slice(bytes.as_mut_slice()).map_err(|err| err.to_string())?;

        let mut site_name = SITE_NAME.write();
        *site_name = shop.name;

        let mut base_path = BASE_PATH.write();
        *base_path = shop.base_path;

        let mut categories_route_map = CATEGORIES_ROUTE_MAP.write();
        let mut products_route_map = PRODUCTS_ROUTE_MAP.write();

        for category in &shop.categories {
            for product in &category.products {
                products_route_map.insert(product.path.clone(), product.clone());
            }

            categories_route_map.insert(category.path.clone(), category.clone());
        }

        let mut categories = CATEGORIES.write();
        (*categories).clone_from(&shop.categories);

        Ok((Void, 0, vec![]))
    }

    fn route(
        input: guest::types::RouteInput,
    ) -> Result<(guest::types::RouteOutput, Code, Metadata), String> {
        match input.method.as_str() {
            "GET" => handlers::get(input.path.as_str()),
            "POST" => handlers::post(input.path.as_str(), input.body.as_str()),
            _ => Ok((
                b"not found".to_vec(),
                404,
                vec![("content-type".into(), "text/plain".into())],
            )),
        }
    }
}

export!(Component);
