---
type: definition
kind: object
axis: [data, target]
summary: "A random hierarchy model whose production rules have Zipf-distributed probabilities in one level and uniform probabilities in the others."
source: "[[cagnetta2025learning]]"
locator: "Section 2, items i) to iv)"
review: draft
---

The **random hierarchy model with Zipf-distributed production rules** is the [[Random hierarchy model (definition)|random hierarchy model]] with depth $D$, branching factor $s$, vocabulary size $v$ at each level and $q$ production rules per symbol, in which the class label is drawn uniformly from the $v$ symbols of the top vocabulary, so that there are $v$ classes. At every level except one the $q$ production rules of every symbol are chosen with equal probability $1/q$. At the one nonuniform level, numbered from the input, the rules are ranked by decreasing probability and the rule of rank $r$ is chosen with probability

$$\rho_r \propto r^{-(1+a)}, \qquad r = 1, \dots, q, \qquad \sum_{r=1}^{q} \rho_r = 1,$$

where $a>0$ is the Zipf exponent. The uniform random hierarchy model is the special case in which $\rho_r = 1/q$ at every level.

> [!notation]
> - $a$ — the Zipf exponent: the exponent that sets how fast the production-rule probabilities $\rho_r$ decay with the rank $r$.
> - $r$ — the rank of a production rule at the nonuniform level, from $1$ for the most probable rule to $q$ for the least probable.
> - $\rho_r$ — the probability of the production rule of rank $r$ at the nonuniform level.

```quote
Each rule can be picked with probability $f^{\scriptscriptstyle(\ell)}_{k}$, with $k\,{=}\,1,\dots,m$ and $\sum_{k}f^{\scriptscriptstyle(\ell)}_{k}\,{=}\,1$ for all $\ell$;
The Random Hierarchy Model (RHM) of (Cagnetta et al., 2024) corresponds to setting $f_{k}^{(\ell)}\,{=}\,1/m$ for all $k$’s and $\ell$’s. Here, mimicking the power-law distribution of word frequencies (Corral et al., 2015), we set the production rule distribution to be uniform in all but one layer $\ell$, where it follows a Zipf law (Hutter, 2021; Michaud et al., 2023), $f^{\scriptscriptstyle(\ell)}_{k}\propto k^{-(1+a)}$.
```

## Remarks

- The source writes `L` for the depth, `m` for the number of production rules per symbol, `k` for the rank of a rule and `\ell` for the level, and does not name the number of classes separately because the label is a uniformly drawn symbol of the top vocabulary. This note writes $D$, $q$, $r$ and says that there are $v$ classes; it uses $k$ for a level, following [[Random hierarchy model (definition)]].
- Only one level is nonuniform here: the source takes the distribution to be uniform in all but one layer, and a footnote says that putting Zipf rules at all levels would change the distribution of input features, while conjecturing that the main conclusions would still hold.
- The source uses the same symbol `f_k` for the rule probabilities at the nonuniform level; this note drops the level superscript because only one level is nonuniform.
