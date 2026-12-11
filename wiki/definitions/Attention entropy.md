---
type: definition
kind: quantity
summary: The entropy of a row of an attention map, the number of nats needed on average to describe the key that a query attends to, averaged over the queries of the layer.
source: "[[zhai2023stabilizing]]"
locator: "Section 3.1"
uses: ["[[Attention map]]"]
review: draft
---

The **attention entropy** of row $i$ of an [[attention map]] $A$ is the entropy of the distribution that the row gives to the $n_{\text{key}}$ keys:

$$\mathrm{H}(A_i) = -\sum_{j=1}^{n_{\text{key}}} A_{ij}\log A_{ij},$$

measured in nats, the negative sum of the probability times its logarithm over the keys. The attention entropy of the layer is the average of this over its $n_{\text{query}}$ rows.

```quote
We define the attention entropy of a row $i$ of $A$ by $\text{Ent}(A_{i})=-\sum_{j=1}^{T}A_{i,j}\log(A_{i,j})$. Let $\text{Ent}(A)=\frac{1}{T}\sum_{i=1}^{T}\text{Ent}(A_{i})$ denote the average attention entropy of $A$.
```

> [!notation]
> - $\mathrm{H}$ — the entropy of a random variable or of its distribution.

## Remarks

- The source writes the number of keys as `T` and the entropy as `Ent`; here the number of keys is $n_{\text{key}}$, from [[Scaled dot-product attention]], and the entropy is upright $\mathrm{H}$ as everywhere in the wiki.
- The entropy is largest, $\log n_{\text{key}}$, when a query spreads its weight uniformly over the keys, and smallest, zero, when it puts all of it on one key. A low attention entropy therefore means a concentrated attention map.
- The average over queries is what the source measures during training; a head whose queries attend to different positions can have a low average entropy, and the average says nothing about whether they agree with one another.