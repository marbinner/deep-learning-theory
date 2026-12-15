---
type: assumption
summary: "The diagonal key and query weights start with no directional bias: their entrywise product is zero and the sum of their squared entries is twice a fixed nonzero vector squared."
axis: initialization
source: "[[sheen2024implicit]]"
locator: "condition (13)"
review: draft
---

Let the diagonal key and query weights of an attention layer start at the vectors $u$ and $v$, with their entrywise product the vector $c$. The **zero directional bias** condition holds when

$$c = 0, \qquad u^{\odot 2} + v^{\odot 2} = 2\, g^{\odot 2},$$

for a vector $g$ with every entry nonzero, where $a^{\odot 2}$ squares every entry of a vector $a$ and the product is taken entrywise. The first equation sets the product $c$ to zero, so the two weights start with no direction; the second fixes the sum of the squared entries at a fixed nonzero vector, so the flow does not get stuck at the initialization.

> [!notation]
> - $u$ — the diagonal key weights of the attention layer, as a vector.
> - $v$ — the diagonal query weights of the attention layer, as a vector.
> - $c$ — the entrywise product of the diagonal key and query weights.
> - $g$ — the fixed nonzero vector that the sum of the squared diagonal weights is set to.
> - $a$ — a vector whose entries $a^{\odot 2}$ are squared entrywise.

```quote
Setting $\beta(0)=0$ ensures that there is no directional bias at initialization. Moreover, we require all entries of $\xi_{k}^{\odot 2}(0)+\xi_{q}^{\odot 2}(0)$ to be nonzero so that the gradient flow would not be stuck at initialization.
```

## Remarks

- The condition restricts the initialization of the diagonal weights: the source fixes the starting point by two equations rather than drawing it at random, and chooses the two diagonal weight vectors to satisfy the two equations for a fixed $g$.
- The source uses it in the initialization condition (13) of [[Gradient flow on a one-layer attention model with diagonal weights reaches a global solution of the diagonal attention SVM|Theorem 4.1]] and [[Gradient flow on a one-layer attention model with aligned key and query weights reaches a global solution of the attention SVM|Theorem 5.1]]; together with the alternative parametrization of its Lemma 4.1 it lets the flow be analyzed in coordinates $w_\pm$.
- The source writes the diagonal key and query weights as vectors and their product as a vector; this note writes them as $u$, $v$ and $c$, letters that carry no other meaning in the wiki.