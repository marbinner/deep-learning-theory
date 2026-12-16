---
type: definition
kind: object
summary: "The task in which an adversary enumerates strings of an unknown target language from a countable collection, and an algorithm must eventually output unseen strings of that language."
axis: [data, target, algorithm, regime]
source: "[[kleinberg2024language]]"
locator: "Section 2, Generation"
review: draft
---

Let $\mathcal{U}$ be a countable universe of strings and let $\mathcal{C}=\{C_1,C_2,\dots\}$ be a countable collection of infinite languages, each a subset of $\mathcal{U}$. An adversary chooses a target language $\mathcal{K}\in\mathcal{C}$ without revealing it and enumerates the strings of $\mathcal{K}$ over steps $t=1,2,\dots$; repetitions are allowed, but every string of $\mathcal{K}$ appears at some finite step. Let $\mathcal{S}_t$ be the set of distinct strings that the adversary has presented through step $t$.

**Language generation in the limit** is the task in which an algorithm observes $\mathcal{S}_t$ at each step $t$ and outputs a string $a_t$, without feedback on whether its output belongs to $\mathcal{K}$. The algorithm **generates from $\mathcal{K}$ in the limit** if there is a finite $t^\star$ such that for every $t\ge t^\star$ the output $a_t$ lies in $\mathcal{K}\setminus\mathcal{S}_t$. The finite time $t^\star$ may depend on the target language and on the enumeration order. The task fixes the data stream, the target language and candidate collection, the algorithm's output-only interface, and the asymptotic regime in which $t$ grows without bound.

```quote
In each step, the algorithm observes $S_{t}$ and must
output a string $a_{t}$ (its guess for an unseen string in ${K}$).
The algorithm generates from ${K}$ in the limit if there
is some $t^{*}$ such that for all steps $t\geq t^{*}$, the algorithm’s guess
$a_{t}$ belongs to ${K}-S_{t}$.
```

> [!notation]
> - $\mathcal{U}$ — the countable universe of strings from which languages are drawn.
> - $\mathcal{C}$ — the countable collection of candidate infinite languages.
> - $C_i$ — the $i$-th candidate language, an infinite subset of $\mathcal{U}$.
> - $\mathcal{K}$ — the unknown target language chosen from $\mathcal{C}$.
> - $\mathcal{S}_t$ — the set of distinct strings that the adversary has enumerated through step $t$.
> - $a_t$ — the string the algorithm outputs at step $t$.
> - $t^\star$ — the finite step after which every output lies in $\mathcal{K}\setminus\mathcal{S}_t$.

## Remarks

The source writes the candidate collection as `\mathcal{C}`, the target language as `K`, the seen set as `S_t`, the output as `a_t` and the stabilization time as `t^*`; this note writes them $\mathcal{C}$, $\mathcal{K}$, $\mathcal{S}_t$, $a_t$ and $t^\star$, because the wiki uses $K$ for a kernel and $S$ for a training sample.

The collection may contain repetitions, and every language in it is assumed infinite, since an algorithm cannot output new strings forever from a finite language (Section 2). The algorithm receives only positive strings of the target language; it gets no negative examples and no information about whether its outputs are correct.
