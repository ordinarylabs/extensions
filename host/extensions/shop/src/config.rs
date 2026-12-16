// Copyright (C) 2026 The Ordinary Authors.
//
// SPDX-License-Identifier: BSD-3-Clause

use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Shop {
    pub name: String,
    pub base_path: String,
    pub categories: Vec<Category>,
}

#[derive(Deserialize, Clone)]
pub struct Category {
    pub name: String,
    pub path: String,

    pub products: Vec<Product>,
}

#[derive(Deserialize, Clone)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub path: String,
    pub price: u32,
    pub description: String,
    pub image: ProductImage,
}

#[derive(Deserialize, Clone)]
pub struct ProductImage {
    pub path: String,
    pub alt: String,
}
