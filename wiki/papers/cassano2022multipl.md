---
type: paper
title: "MultiPL-E: A Scalable and Polyglot Approach to Benchmarking Neural Code Generation"
authors: [Federico Cassano, John Gouwar, Daniel Nguyen, Sydney Nguyen, Luna Phipps-Costin, Donald Pinckney, Ming-Ho Yee, Yangtian Zi, Carolyn Jane Anderson, Molly Q Feldman, Arjun Guha, Michael Greenberg, Abhinav Jangda]
year: 2023
venue: "IEEE Transactions on Software Engineering, 49(7), 3675-3691"
arxiv: "2208.08227"
doi: 10.1109/TSE.2023.3267446
summary: "The MultiPL-E paper: compilers that translate the Python benchmarks HumanEval and MBPP into 18 more languages, and a multilingual code correctness evaluation of Codex, CodeGen and InCoder."
review: draft
---

## What it shows

- MultiPL-E translates unit-test-driven Python code generation benchmarks to new languages with a suite of small compilers, each of which translates a problem's function signature, unit tests, comment and type annotations, leaving the body of the function to the code generation model to synthesise; the paper uses it to extend HumanEval and MBPP to 18 additional programming languages.

## Limits

The paper evaluates three state-of-the-art code generation models — Codex, CodeGen and InCoder — on the translated benchmarks.
