---
type: definition
kind: object
summary: The two-party function on two N-bit strings that equals 1 exactly when the two strings have no coordinate at which both are 1.
source: "[[roughgarden2015communication]]"
locator: "Section 2.1"
review: draft
---

On two $N$-bit strings $u, v \in \{0,1\}^N$, the **set disjointness** function $\mathrm{Disj}(u,v)$ equals $1$ exactly when there is no coordinate $j$ with $u_j = v_j = 1$, that is, when the two subsets of $\{1,\dots,N\}$ that the strings encode are disjoint, and equals $0$ otherwise.

```quote
Recall that an input of Disjointness is defined by $\mathbf{x},\mathbf{y}\in\{0,1\}^{n}$, which we view as characteristic vectors of two subsets of $\{1,2,\ldots,n\}$, and the output should be “0” is there is an index $i$ with $x_{i}=y_{i}=1$ and “1” otherwise.
```

> [!notation]
> - $\mathrm{Disj}$ — set disjointness on two bit strings of length $N$; the source writes it `Disjointness`.
> - $N$ — the length of the input bit strings; the source writes it `n`, because $n$ is the wiki's number of training examples.
> - $u$, $v$ — the inputs held by Alice and Bob.

## Remarks

- The source's sentence has the typo "is there is an index"; the quote keeps it.
- Set disjointness is the task behind the linearly many loops of [[Set disjointness needs linearly many loops when the key-value cache is frozen]].
