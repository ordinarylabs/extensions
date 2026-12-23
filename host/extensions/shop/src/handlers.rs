// Copyright (C) 2026 The Ordinary Authors.
//
// SPDX-License-Identifier: BSD-3-Clause

use crate::ordinary::guest;
use crate::ordinary::host::types::{Code, Metadata};
use crate::templates::{
    CartHtmlTemplate, CategoryHtmlTemplate, IndexHtmlTemplate, MainJsTemplate, ProductHtmlTemplate,
};
use crate::{BASE_PATH, CATEGORIES, CATEGORIES_ROUTE_MAP, PRODUCTS_ROUTE_MAP, SITE_NAME};
use askama::Template;

#[expect(clippy::too_many_lines)]
pub fn get(path: &str) -> Result<(guest::types::RouteOutput, Code, Metadata), String> {
    match path {
        "/favicon.svg" => {
            const FAVICON_SVG: &[u8] = include_bytes!("../favicon.svg");

            Ok((
                FAVICON_SVG.to_vec(),
                200,
                vec![("content-type".into(), "image/svg+xml".into())],
            ))
        }
        "/styles.css" => {
            const STYLES_CSS: &[u8] = include_bytes!("../styles.css");

            Ok((
                STYLES_CSS.to_vec(),
                200,
                vec![("content-type".into(), "text/css".into())],
            ))
        }
        "/main.js" => {
            let base_path = BASE_PATH.read();

            let template = MainJsTemplate {
                base_path: base_path.as_str(),
            };

            let mut content = vec![];
            template
                .write_into(&mut content)
                .map_err(|err| err.to_string())?;

            Ok((
                content,
                200,
                vec![("content-type".into(), "text/javascript".into())],
            ))
        }
        "/" | "/index" | "/index.html" => {
            let categories = CATEGORIES.read();

            let base_path = BASE_PATH.read();
            let site_name = SITE_NAME.read();

            let template = IndexHtmlTemplate {
                base_path: base_path.as_str(),
                site_name: site_name.as_str(),
                categories: &categories,
            };

            let mut content = vec![];
            template
                .write_into(&mut content)
                .map_err(|err| err.to_string())?;

            Ok((
                content,
                200,
                vec![("content-type".into(), "text/html".into())],
            ))
        }
        "/cart" | "/cart.html" => {
            let categories = CATEGORIES.read();

            let base_path = BASE_PATH.read();
            let site_name = SITE_NAME.read();

            let template = CartHtmlTemplate {
                base_path: base_path.as_str(),
                site_name: site_name.as_str(),
                categories: &categories,
            };

            let mut content = vec![];
            template
                .write_into(&mut content)
                .map_err(|err| err.to_string())?;

            Ok((
                content,
                200,
                vec![("content-type".into(), "text/html".into())],
            ))
        }
        _ => {
            let categories_route_map = CATEGORIES_ROUTE_MAP.read();

            if let Some(category) = categories_route_map.get(path) {
                let categories = CATEGORIES.read();

                let base_path = BASE_PATH.read();
                let site_name = SITE_NAME.read();

                let template = CategoryHtmlTemplate {
                    base_path: base_path.as_str(),
                    site_name: site_name.as_str(),
                    categories: &categories,
                    category,
                };

                let mut content = vec![];
                template
                    .write_into(&mut content)
                    .map_err(|err| err.to_string())?;

                return Ok((
                    content,
                    200,
                    vec![("content-type".into(), "text/html".into())],
                ));
            }

            let products_route_map = PRODUCTS_ROUTE_MAP.read();

            if let Some(product) = products_route_map.get(path) {
                let categories = CATEGORIES.read();

                let base_path = BASE_PATH.read();
                let site_name = SITE_NAME.read();

                let template = ProductHtmlTemplate {
                    base_path: base_path.as_str(),
                    site_name: site_name.as_str(),
                    categories: &categories,
                    product,
                };

                let mut content = vec![];
                template
                    .write_into(&mut content)
                    .map_err(|err| err.to_string())?;

                return Ok((
                    content,
                    200,
                    vec![("content-type".into(), "text/html".into())],
                ));
            }

            Ok((
                b"not found".to_vec(),
                404,
                vec![("content-type".into(), "text/plain".into())],
            ))
        }
    }
}

pub fn post(path: &str, body: &str) -> Result<(guest::types::RouteOutput, Code, Metadata), String> {
    match path {
        "/checkout" => Ok((
            body.as_bytes().to_vec(),
            200,
            vec![("content-type".into(), "application/json".into())],
        )),
        _ => Ok((
            b"not found".to_vec(),
            404,
            vec![("content-type".into(), "text/plain".into())],
        )),
    }
}
