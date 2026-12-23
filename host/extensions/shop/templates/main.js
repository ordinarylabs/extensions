// Copyright (C) 2026 The Ordinary Authors.
//
// SPDX-License-Identifier: BSD-3-Clause

import {px, events} from "/.ordinary/v1/js";

const BASE_PATH = "{{ base_path }}";
const ORDINARY_SHOP_CART_ITEMS = "ORDINARY_SHOP_CART_ITEMS";

px();

class Cart {
    constructor() {
        this.products = JSON.parse(localStorage.getItem(ORDINARY_SHOP_CART_ITEMS) ?? "[]");

        this.cartCountEl = document.getElementById("cart-count");
        this.cartCountEl.textContent = this.products.length.toString();
    }

    addProduct(id) {
        this.products.push(id);

        localStorage.setItem(ORDINARY_SHOP_CART_ITEMS, JSON.stringify(this.products));
        this.cartCountEl.textContent = this.products.length.toString();

        events.info("added to cart", {product_id: id});
    }
}

async function init() {
    const cart = new Cart();

    const addToCartButtons = document.querySelectorAll("button[class=add-to-cart]");

    for (const addToCartButton of addToCartButtons) {
        const productId = addToCartButton.dataset.productId;

        addToCartButton.addEventListener("click", () => {
            cart.addProduct(productId);
        });
    }

    const cartItems = document.getElementById("cart-items");

    if (cartItems) {
        for (let i = 0; i < cart.products.length; i++) {
            const item = document.createElement("h2");
            item.textContent = cart.products[i];
            cartItems.appendChild(item);
        }
    }

    const checkoutButton = document.getElementById("checkout");

    if (checkoutButton) {
        checkoutButton.addEventListener("click", async () => {
            const res = await fetch(`${BASE_PATH}/checkout`, {
                method: "POST",
                body: JSON.stringify({test: "hello"}),
            });

            const json = await res.json();
            events.info("res", json);
        });
    }
}

document.addEventListener("DOMContentLoaded", init);