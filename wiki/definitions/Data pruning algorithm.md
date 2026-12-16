---
type: definition
kind: procedure
summary: A rule that takes a dataset and a compression level and returns a subset with that fraction of the examples.
axis: data
source: "[[ayed2023data]]"
locator: "Definition 1"
review: draft
---

A **data pruning algorithm** is a rule that maps a finite dataset of $n$ examples and a compression level $r \in (0, 1]$ to a subset of that dataset with exactly $n_{\mathrm{prune}} = r n$ examples when $r n$ is an integer (the source notes that one can take the integer part of $r n$ otherwise). The subset is the **coreset**, and one run of the rule is a **one-shot pruning**: the subset is chosen once and the model is then trained on it from scratch.

> [!notation]
> - $r$ — the compression level: the fraction of the examples kept after pruning.
> - $n_{\mathrm{prune}}$ — the number of examples kept, $n_{\mathrm{prune}} = r n$.

```quote
We say that a function $\mathcal{A}:\mathcal{C}\times(0,1]\to\mathcal{C}$ is a data pruning algorithm if for all $Z\in\mathcal{C},r\in(0,1]$, such that $r|Z|$ is an integer [...] we have the following

$\mathcal{A}(Z,r)\subset Z$

$|\mathcal{A}(Z,r)|=r|Z|$

where $|.|$ refers to the cardinal number. The number $r$ is called the compression level and refers to the fraction of the data kept after pruning.
```

```figure
id: data-pruning-compression
title: Retained examples against initial examples at compression level *r*
about: The definition of a data pruning algorithm, Definition 1 of Ayed and Hayou, Data pruning and neural scaling laws: fundamental limitations of score-based algorithms (2023): a dataset of n examples pruned at compression level r leaves exactly n_prune = r n examples in the coreset when r n is an integer, and the integer part of r n otherwise as the source's footnote notes. Drawn for initial examples n from 1 to 100 and compression level r from 0.1 to 1, with the grey line n_prune = n at r = 1 shown for comparison.
x: initial examples *n* | 1 .. 100
y: retained examples *n*_prune | 0 .. 100
control: r | compression level *r* | 0.1 .. 1 step 0.1 | 0.5
series: retained examples | floor(r * x)
series: no pruning | x | grey
```

## Remarks

- [[ayed2023data]] writes the compression level as `r` and the retained fraction of the data as `r`; [[sorscher2022beyond]] writes the fraction kept as `f`. This note uses $r$ for both.
- The definition fixes the size of the coreset and no more. What the rule looks at, such as the labels, a trained probe model or the geometry of the inputs, is what distinguishes one pruning algorithm from another.
- A rule that returns a uniformly random subset of the required size is **random pruning**. Its coreset has the distribution of the full dataset, which makes it the baseline that a score-based rule has to beat.
