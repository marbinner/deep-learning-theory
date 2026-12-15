---
type: definition
kind: quantity
summary: The minimum over deterministic two-party protocols that compute a function of the largest number of bits sent on any input.
source: "[[roughgarden2015communication]]"
locator: "Section 4.2.1"
uses: ["[[Two-party communication protocol]]"]
review: draft
---

The **deterministic communication complexity** $\mathrm{D}(g)$ of a function $g : \mathcal{U} \times \mathcal{Z} \to \{0,1\}$ is the minimum, over the [[Two-party communication protocol|deterministic protocols]] that compute $g$, of the protocol's cost: the largest number of bits it sends on any input pair $(u,v) \in \mathcal{U} \times \mathcal{Z}$. If the inputs are $N$-bit strings, so that $\mathcal{U} = \mathcal{Z} = \{0,1\}^N$, the complexity is a number of bits in the worst case over the two inputs.

```quote
Like with one-way protocols, we define the cost of a protocol as the maximum number of bits it ever sends, ranging over all inputs. The communication complexity of a function is then the minimum communication cost of a protocol that correctly computes it.
```

> [!notation]
> - $\mathrm{D}$ — the deterministic communication complexity of $g$.
> - $N$ — the length of the input bit strings; the source writes it `n`, because $n$ is the wiki's number of training examples.
> - $c$ — the cost of a deterministic protocol: the largest number of bits it sends.

## Remarks

- The source names the deterministic communication complexity only in words; here the function is $g$ and the complexity is upright $\mathrm{D}$, because $f$ is the model's output function throughout the wiki.
- The cost is the maximum number of bits sent over all inputs, so a protocol whose cost is $c$ has at most $2^{c}$ distinct transcripts and at most $2^{c}$ leaves in its protocol tree ([[roughgarden2015communication]], Section 4.2.4, proof of Theorem 4.3).
