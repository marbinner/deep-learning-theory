---
type: assumption
axis: architecture
summary: The weight matrices of the frozen network, and the products of its layers with the best low-rank approximations of the layer differences added, are non-singular.
source: "[[zeng2024expressive]]"
locator: "Assumption 1"
review: draft
---

For a fixed adapter rank $r$, let $M = \lfloor L/\bar L \rfloor$. Let $P_i = \{(i-1)M+1, \dots, iM\}$ for $i = 1, \dots, \bar L - 1$, and let $P_{\bar L} = \{(\bar L-1)M+1, \dots, L\}$ be the last block, which may have more than $M$ layers. Every weight matrix $W_l$ of the frozen network, and every matrix formed by adding to the product $\prod_{l \in P_i} W_l$ the best rank-$k$ approximation of the difference between the target weight matrix of layer $i$ and that product, is non-singular, for every target layer $i$ and every $k \le r(M-1)$. The paper states the condition for the uniform partition of the layers, in which the first $\bar L - 1$ blocks have $M$ layers and the last block has the remaining layers.

```quote
For a fixed LoRA-rank $R\in[D]$, the weight matrices of the frozen model $({\bm{W}}_{l})_{l=1}^{L}$ and matrices $\left(\prod_{l\in P^{\text{u}}_{i}}{\bm{W}}_{l}\right)+{\operatorname{LR}}_{r}({\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{}}_{i}-\prod_{l\in P^{\text{u}}_{i}}{\bm{W}}_{l})$ are non-singular for all $r\leq R({M}-1)$ and $i\in[{\macc@depth\char 1\relax\macc@set@skewchar\macc@nested@a 111{L}}]$.
```

> [!notation]
> - $M$ — the number of frozen layers used for each layer of the target: $M = \lfloor L/\bar L \rfloor$.
> - $r$ — the rank of the adapters.
> - $P_i$ — the block of consecutive frozen layers used for layer $i$ of the target network.


## Remarks

- The paper writes the adapter rank as `R` and the rank in the approximation as `r`; this note writes the adapter rank as $r$ and the approximation rank as $k$.
- The paper shows that the condition holds with probability one when the entries of all the weight matrices are drawn independently from continuous distributions (Lemma 3), and states that it is therefore mild.
- The condition is on the weights, not on the activation or the data; it is what makes the construction of the adapters possible.
