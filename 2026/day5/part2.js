#!/usr/bin/env node

// @ts-check

import { readFile } from "node:fs/promises";

/**
 * @readonly
 * @enum {string}
 */
const ButtonKind = {
    Append: 'a',
    Multiply: 'm',
    Divide: 'd',
    Replace: 'r',
    ToOctal: 'o',
    Backspace: 'b',
};

/**
 * @typedef {Object} Button
 * @property {ButtonKind} kind
 * @property {?number} value1
 * @property {?number} value2
 */

/**
 * @param {string} input
 * @returns {Button[]}
 */
function parseButtons(input) {
    return input.trimEnd().split(" ").map(btn => {
        switch (btn) {
            case "[oct]":
                return { kind: ButtonKind.ToOctal, value1: null, value2: null };

            case "[bksp]":
                return { kind: ButtonKind.Backspace, value1: null, value2: null };
        }

        switch (btn[1]) {
            case "*":
                return { kind: ButtonKind.Multiply, value1: parseInt(btn.slice(2, -1)), value2: null };

            case "/":
                return { kind: ButtonKind.Divide, value1: parseInt(btn.slice(2, -1)), value2: null };
        }

        const idx = btn.indexOf("-");

        if (idx != -1) {
            return {
                kind: ButtonKind.Replace,
                value1: parseInt(btn.slice(1, idx)),
                value2: parseInt(btn.slice(idx + 2, -1)),
            }
        }


        return {
            kind: ButtonKind.Append,
            value1: parseInt(btn.slice(1, -1)),
            value2: null,
        }
    });
}

/**
 * @param {Button} btn
 * @param {number} value
 * @returns {number}
 */
function evaluate(btn, value) {
    switch (btn.kind) {
        case ButtonKind.Append:
            return value * 10 + /** @type {number} */ (btn.value1);

        case ButtonKind.Multiply:
            return value * /** @type {number} */ (btn.value1);

        case ButtonKind.Divide:
            return Math.floor(value / /** @type {number} */ (btn.value1));

        case ButtonKind.Replace:
            return parseInt(
                value
                    .toString()
                    .replaceAll(
                        (/** @type {number} */ (btn.value1)).toString(),
                        (/** @type {number} */ (btn.value2)).toString(),
                    ),
            );

        case ButtonKind.ToOctal:
            return parseInt(value.toString(8));

        case ButtonKind.Backspace: {
            const tmp = value.toString();

            if (tmp.length > 1) {
                return parseInt(tmp.slice(0, -1));
            }

            return 0;
        }

        default:
            throw new Error("bad button kind: " + btn.kind);
    }
}

/**
 * @param {Button} btn
 * @param {number} value
 * @returns {string}
 */
function key(btn, value) {
    let key = "";

    switch (btn.kind) {
        case ButtonKind.Append:
            key = "+" + /** @type {number} */ (btn.value1).toString();
            break;

        case ButtonKind.Multiply:
            key = "*" + /** @type {number} */ (btn.value1).toString();
            break;

        case ButtonKind.Divide:
            key = "/" + /** @type {number} */ (btn.value1).toString();
            break;

        case ButtonKind.Replace:
            key = (/** @type {number} */ (btn.value1)).toString() + "->" + (/** @type {number} */ (btn.value2)).toString();
            break;

        case ButtonKind.ToOctal:
            key = "o"
            break;

        case ButtonKind.Backspace:
            key = "b";
            break;

        default:
            throw new Error("bad button kind: " + btn.kind);
    }

    return key + "=" + value.toString();
}

/**
 * @param {Button[]} buttons
 * @param {Set<number>} values
 * @param {number} value
 */
function collect(buttons, values, value, state = new Set()) {
    for (const btn of buttons) {
        const k = key(btn, value);

        if (state.has(k)) {
            continue;
        }

        const tmp = evaluate(btn, value);

        if (tmp <= 9_999) {
            state.add(k);
            values.add(tmp);

            collect(buttons, values, tmp, state);
        }
    }
}

async function main() {
    const contents = await readFile("./input");
    const buttons = parseButtons(contents.toString());
    /** @type {Set<number>} */
    let values = new Set();

    collect(buttons, values, 0);

    let result = 0;

    for (const value of values) {
        result += value;
    }

    console.log(result);
}

main();
