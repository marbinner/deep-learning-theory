---
type: definition
kind: object
summary: A source domain and a target domain, each an input distribution together with a labeling function, with a hypothesis's error measured on each domain.
axis: [data, target]
source: "[[Ben-David et al. 2010]]"
locator: "Section 3"
review: draft
---

A **domain** is a pair of a probability distribution over the input space and a labeling function, which may take fractional values in $[0,1]$. In domain adaptation the learner has a source domain and a target domain, written here with subscript $0$ for the source and subscript $1$ for the target: $(\mathcal{D}_0, g_0)$ and $(\mathcal{D}_1, g_1)$, where $\mathcal{D}_0$ and $\mathcal{D}_1$ are probability distributions over the input space $\mathcal{X}$ and $g_0, g_1 \colon \mathcal{X} \to [0, 1]$ are the source and target labeling functions. A hypothesis is a classifier $h \colon \mathcal{X} \to \{0, 1\}$. Its risk on the source domain is its expected absolute difference from the source labeling function,

$$R_0(h) = \mathbb{E}_{x \sim \mathcal{D}_0}\bigl[\,\lvert h(x) - g_0(x) \rvert\,\bigr],$$

and likewise $R_1(h) = \mathbb{E}_{x \sim \mathcal{D}_1}[\,\lvert h(x) - g_1(x) \rvert\,]$ on the target domain. For two hypotheses $h$ and $h'$, $R_0(h, h')$ and $R_1(h, h')$ denote the same expectation with $h'$ in place of the labeling function.

```quote
We define a domain as a pair consisting of a distribution $D$ on inputs $X$ and a labeling function $f : X \to [0, 1]$, which can have a fractional (expected) value when labeling occurs non-deterministically. [...] We denote by $\langle D_S, f_S \rangle$ the source domain and $\langle D_T, f_T \rangle$ the target domain. A hypothesis is a function $h : X \to \{0, 1\}$.
```

> [!notation]
> - $h$ — a hypothesis in the class $\mathcal{F}$.
> - $g$ — a labeling function mapping the input space to $[0, 1]$; $g_0$ and $g_1$ are the source and target labeling functions.

## Remarks

- The source writes the labeling functions as `f_S` and `f_T` and the two domain errors as `epsilon_S` and `epsilon_T`. Here the domains carry subscripts $0$ and $1$, and the labeling functions and risks are $g_0, g_1$ and $R_0, R_1$, because the wiki reserves $f$ for the function a model computes and does not fix `epsilon` for domain errors wiki-wide.
- The source defines a domain as a distribution and a labeling function together. This note names the data and target parts of the setup; the error formula is the condition [[Absolute-difference error on a domain]].
