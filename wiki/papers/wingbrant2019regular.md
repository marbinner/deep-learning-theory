---
type: paper
title: "Regular languages, derivatives and finite automata"
authors: ["Ola Wingbrant"]
year: 2019
venue: "arXiv preprint"
arxiv: "1907.13577"
summary: A self-contained introduction to regular languages, Brzozowski derivatives, deterministic finite automata and the pumping lemma, written for educational purposes.
review: draft
---

## What it shows

- The report develops regular languages through Brzozowski derivatives: a regular language has finitely many different derivatives (Theorem 22), and the derivatives with respect to the prefixes of a word must repeat (Theorem 20).
- It states the pumping lemma for regular languages (Theorem 25): for a regular language there is a pumping length such that every sufficiently long string can be written as a prefix, a non-empty middle and a suffix, in such a way that the middle can be repeated any number of times and the resulting string is still in the language; the condition is necessary but not sufficient.
- It gives the standard automata definitions — the deterministic finite automaton as a tuple with a transition function and accepting states, and the equivalence of regular expressions, derivatives and automata.

## Limits

- The report is written for educational purposes and proves the standard results; it adds no new theorem about neural networks or about machine learning.
- The pumping lemma is stated only as a necessary condition; the report does not use it to separate a specific language.