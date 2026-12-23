// Copyright (C) 2026 The Ordinary Authors.
//
// SPDX-License-Identifier: BSD-3-Clause

use crate::config::{Category, Product};
use askama::Template;

#[derive(Template)]
#[template(path = "admin/index.html")]
pub struct AdminIndexHtmlTemplate<'a> {
    pub ext_name: &'a str,
    pub app_domain: &'a str,
}

#[derive(Template)]
#[template(path = "main.js")]
pub struct MainJsTemplate<'a> {
    pub base_path: &'a str,
}

#[derive(Template)]
#[template(path = "index.html")]
pub struct IndexHtmlTemplate<'a> {
    pub base_path: &'a str,
    pub site_name: &'a str,
    pub categories: &'a Vec<Category>,
}

#[derive(Template)]
#[template(path = "cart.html")]
pub struct CartHtmlTemplate<'a> {
    pub base_path: &'a str,
    pub site_name: &'a str,
    pub categories: &'a Vec<Category>,
}

#[derive(Template)]
#[template(path = "category.html")]
pub struct CategoryHtmlTemplate<'a> {
    pub base_path: &'a str,
    pub site_name: &'a str,
    pub categories: &'a Vec<Category>,
    pub category: &'a Category,
}

#[derive(Template)]
#[template(path = "product.html")]
pub struct ProductHtmlTemplate<'a> {
    pub base_path: &'a str,
    pub site_name: &'a str,
    pub categories: &'a Vec<Category>,
    pub product: &'a Product,
}
