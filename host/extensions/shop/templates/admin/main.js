import {Client, events} from "/embedded.js";

async function init() {
    const client = new Client();

    const res = await client.get("/test.json");
    const dec = new TextDecoder();

    const text = dec.decode(res.body);
    const json = JSON.parse(text);

    events.info("hello there", json);

    const headerEl = document.getElementsByTagName("header")[0];
    headerEl.textContent = text;
}

document.addEventListener("DOMContentLoaded", init);