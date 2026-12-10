---
type: definition
kind: object
axis: [data, target]
summary: The random hierarchy model with its correlations removed, in which every tuple of features is equally likely in every class, so that no local input-label correlation survives.
source: "[[cagnetta2023how]]"
locator: "Section III.4"
review: draft
---

The **uncorrelated random hierarchy model** is the [[Random hierarchy model (definition)]] in which the correlations that the random rules induce between input features and the class label are removed. It is obtained by replacing the composition rules by rules that make every feature equally likely in every class: an $s$-tuple of level-$k$ features belongs to each class with probability $1/C$, independently of the tuple, of its position in the input, of the level $k$ and of the class.

The task is then a classification task on the same inputs in which the label is independent of every local patch of the input. The source notes that the model generalizes the parity problem, which it recovers at $q = v = C = 2$ (Section III.4).

```quote
Removing such correlations implies that, at any level, features are uniformly distributed among classes. This is achieved enforcing that a tuple $\bm{\mu}$ in the $j-$th patch at level $\ell$ belongs to a class $\alpha$ with probability $n_{c}^{-1}$, independently on $\bm{\mu}$, $j$, $\ell$ and $\alpha$, as discussed in Subsection III.1.
```

## Remarks

- The source writes `n_c` for the number of classes and `m` and `v` for the number of synonyms and the vocabulary size; this note uses $C$, $q$ and $v$, and $k$ for the level, as the definition of the model does.
- The uncorrelated model keeps the architecture of the task, that is, its input dimension $d = s^D$ and its branching factor, and removes only the dependence of the label on the input. It is therefore the control for a statement about the model with its rules drawn at random.
