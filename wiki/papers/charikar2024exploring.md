---
type: paper
title: "Exploring Facets of Language Generation in the Limit"
authors: [Moses Charikar, Chirag Pabbaraju]
year: 2024
arxiv: "2411.15364"
summary: Shows every countable language collection can be non-uniformly generated, separates this from membership-query generation, and characterizes and bounds exhaustive generation with breadth.
review: draft
---

## What it shows

- Every countable collection of infinite languages has a generator that non-uniformly generates in the limit: for each target language there is a language-dependent sample bound, independent of the enumeration order, after which every output is a new string of the target language (Theorem 1).
- No algorithm that uses only membership queries can non-uniformly generate from all countable collections; the obstruction already holds for a collection of two languages (Theorem 2 and Theorem 7).
- Exhaustive generation in the limit, which requires eventual validity together with a generate-only mode that covers the whole target language, is impossible for a countable collection of regular languages (Definition 5 and Theorem 3).
- A collection can be exhaustively generated if and only if it satisfies Weak Angluin's Condition with Existence (Theorem 4). A stronger computable version suffices with membership queries (Proposition 6.3).
- Exhaustive generation is strictly weaker than generation with breadth: a non-identifiable collection that can be exhaustively generated cannot be generated with breadth (Example 9 and Claim 5.2).
- Uniform generation with feedback is characterized by finiteness of the Generation-Feedback dimension (Theorem 5).

## Limits

The positive non-uniform generation algorithm needs an oracle that decides whether the intersection of a finite set of languages is finite, in addition to membership queries (Section 3). The negative results concern generation in the limit rather than finite-sample rates, and the impossibility for exhaustive generation concerns a particular countable collection of regular languages.
