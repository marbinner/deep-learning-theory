---
type: result
summary: "No deterministic algorithm restricted to membership queries can non-uniformly generate in the limit from every countable language collection, even from every pair of languages."
rigor: proved
kind: theorem
provenance: published
source: "[[charikar2024exploring]]"
locator: "Theorem 2"
assumes: ["[[Language generation in the limit (definition)]]", "[[Membership-query access to a language collection (definition)]]"]
independent-of: [architecture, initialization, objective]
about: ["[[Language generation in the limit]]"]
review: draft
---

Any algorithm that non-uniformly generates in the limit from all countable collections of languages cannot be implemented using only membership queries. The lower bound already applies to collections of two languages: for every deterministic algorithm that queries only membership in candidate languages, there is a collection $\mathcal{C}=\{C_0,C_1\}$ of two infinite languages for which the algorithm has no non-uniform generation bound — for one of the two languages, no bound $t^\star$ works, because for every $t^\star$ there is an enumeration and a step $t$ with $\lvert\mathcal{S}_t\rvert\ge t^\star$ at which the output is not in the target language minus the seen set (Theorem 7).

```quote
Any algorithm that non-uniformly generates from all countable collections cannot be solely implemented with membership queries.
```

## Remarks

This does not contradict the membership-query implementation of the generation-in-the-limit algorithm of [[kleinberg2024language]], nor the uniform generation algorithm for finite collections: those algorithms use a priori information about the collection, such as knowing whether an intersection is finite or being given the bound $t(\mathcal{C})$ (Section 4 of the source). The proof of Theorem 7 builds two languages adaptively so that the algorithm cannot tell which is the target before committing to an output.

The non-uniform algorithm behind [[Every countable collection of languages can be non-uniformly generated in the limit]] needs a stronger oracle that decides whether the intersection of a finite set of languages is finite, in addition to membership queries.
