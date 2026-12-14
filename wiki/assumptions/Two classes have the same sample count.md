---
type: assumption
summary: A designated pair of classes has the same positive number of training examples. The other class sizes can differ.
axis: [data, target]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Neural collapse]]", "[[Unconstrained features model]]"]
review: draft
---

Among $C$ classes with positive training counts, fix two different labels $a$ and $a'$ with $n_a=n_{a'}$. Write $r$ for this common count. No equality is required of the other counts.

> [!notation]
> - $C$ — the number of classes.
> - $a$ — a class label, with $a'$ the other label in the pair.
> - $r$ — training examples per class in the pair.

## Remarks

[[Balanced class sizes]] would require the same count for every class. Here only the two chosen labels need to be exchangeable in the list of counts.
