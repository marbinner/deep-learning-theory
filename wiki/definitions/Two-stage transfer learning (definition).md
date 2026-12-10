---
type: definition
kind: procedure
summary: Learning a shared representation from several training tasks and then fitting a new task through the frozen representation.
axis: algorithm
source: "[[tripuraneni2020theory]]"
locator: "Section 2.1, Eqs. (2)–(4)"
review: draft
---

**Two-stage transfer learning** first fits a shared representation $g$ together with task-specific functions $f_1, \dots, f_T$ to $n$ samples from each of $T$ training tasks, by minimizing the average training loss

$$\hat R_{\mathrm{train}}(f_1,\dots,f_T,g)=\frac{1}{n\,T}\sum_{j\in[T]}\sum_{i\in[n]}\ell\bigl(f_j\circ g(x_{ji}),y_{ji}\bigr),$$

and then freezes $g$ and fits a function $f_0$ to $n_0$ fresh samples of a new task. The fit in each stage is an empirical risk minimizer over the function classes.

```quote
We consider transfer learning methods consisting of two phases. In the first phase (the training phase), $t$ tasks with $n$ samples per task are available for learning. Our objective in this phase is to learn the shared feature representation using the entire set of $nt$ samples from the first $j\in[t]$ tasks. In the second phase (the test phase), we are presented with $m$ fresh samples from a new task that we denote as the $0$th task. [...] We estimate the underlying function $f_{0}^{\star}$ for task $0$ by computing the ERM based on the feature representation learned in the first phase.
```

> [!notation]
> - $g$ — the shared representation.
> - $T$ — the number of training tasks.
> - $n_0$ — the number of fresh samples from the new task.

## Remarks

- The source writes the number of training tasks as `t`, the fresh samples as `m` and the representation as `h`. This note writes $T$, $n_0$ and $g$, because the wiki uses $t$ for time, $m$ for a width and $\mathcal{H}$ for a reproducing kernel Hilbert space.
- The second stage is a [[Linear probing (definition)|linear probe]] when $\mathcal{F}$ is a class of linear functions of the representation.