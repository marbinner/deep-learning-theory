---
type: paper
title: "Language Generation in the Limit (paper)"
authors: [Jon Kleinberg, Sendhil Mullainathan]
year: 2024
venue: "Advances in Neural Information Processing Systems 37"
arxiv: "2404.06757"
doi: 10.52202/079017-2111
summary: Shows that an algorithm can generate unseen strings of any language in a countable collection in the limit, even against an adversarial enumeration, and gives stronger uniform and prompted variants.
review: draft
---

## What it shows

- For every countable collection of infinite languages over a countable universe, there is an algorithm that generates from any target language in the limit: after some finite point in an adversarial enumeration, every output is a new string of the target language (Section 2, result (2.1)).
- The generating function can be computed with membership queries to the candidate languages, without knowing the target language or receiving feedback on its outputs (Sections 4 and 5, results (4.5), (5.1) and (5.7)).
- For every finite collection of languages, there is a uniform sample size after which the closure of the seen strings is infinite, so the algorithm can enumerate an infinite sequence of distinct unseen strings from the target language using membership queries (Section 6, result (2.2)).
- In a prompted variant, generation in the limit is possible for every countable collection when the adversary supplies robust prompts (Section 7, result (7.1)), and is possible for non-trivial prompts if the algorithm can answer regular subset queries (result (7.5)).

## Limits

The generation requirement is one-sided: an algorithm may eventually generate only from a narrow subset of the target language, and the paper leaves open whether validity and breadth can be obtained together. The paper treats the languages through a black-box membership oracle and places no computational efficiency requirement on the generating function beyond the stated query access. It does not evaluate the algorithm on language models or natural-language data.
