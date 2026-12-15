---
type: definition
kind: object
summary: A direction in the context representation space in which the difference of every pair of contexts that moves one concept, and no causally separable one, lies.
source: "[[park2023linear]]"
locator: "Definition 2.3"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let a [[softmax language model]] have embedding vectors $e(x)$, and let $c$ be a [[concept variable]]. An **embedding concept direction** $\bar e_c$ is a vector such that

$$e(x_1) - e(x_0) \in \{\alpha \bar e_c : \alpha > 0\}$$

for every pair of contexts $x_0$ and $x_1$ that satisfies both

$$\frac{\mathbb{P}(c=1 \mid x_1)}{\mathbb{P}(c=1 \mid x_0)} > 1 \quad\text{and}\quad \frac{\mathbb{P}(c=1, c'=1 \mid x_1)}{\mathbb{P}(c=1, c'=1 \mid x_0)} = \frac{\mathbb{P}(c=1 \mid x_1)}{\mathbb{P}(c=1 \mid x_0)}$$

for every concept $c'$ that is causally separable from $c$. The first condition says that the direction is relevant to the target concept; the second says that it is not relevant to any causally separable concept other than it, so that the direction belongs to this concept and not to a correlated one.

```quote
We say that $\bar{\lambda}_{W}$ is an embedding representation of a concept $W$ if we have $\lambda_{1}-\lambda_{0}\in\ConeOp(\bar{\lambda}_{W})$ for any context embeddings $\lambda_{0},\lambda_{1}\in\Lambda$ that satisfy $$\frac{\mathbb{P}(W=1~|~\lambda_{1})}{\mathbb{P}(W=1~|~\lambda_{0})}>1\quad\text{and}\quad\frac{\mathbb{P}(W,Z~|~\lambda_{1})}{\mathbb{P}(W,Z~|~\lambda_{0})}=\frac{\mathbb{P}(W~|~\lambda_{1})}{\mathbb{P}(W~|~\lambda_{0})},$$ for each concept $Z$ that is causally separable with $W$. The first condition ensures that the direction is relevant to the target concept, and the second condition ensures that the direction is not relevant to off-target concepts.
```

> [!notation]
> - $\bar e_c$ — the embedding concept direction of the concept variable $c$.
> - $x_0$, $x_1$ — two contexts whose difference moves the concept $c$.
> - $\alpha$ — a positive scale along the cone of a concept direction.

## Remarks

The source calls this an *embedding representation* and writes it `\bar{\lambda}_{W}`. It conditions on the concept probabilities of the two contexts rather than on their probability of the output token, because a context induces a distribution over concepts and not over a single output.

In practice the paper finds it difficult to find pairs of prompts that directly satisfy this definition, and in its experiments it obtains the embedding direction from the unembedding direction through the causal inner product.
