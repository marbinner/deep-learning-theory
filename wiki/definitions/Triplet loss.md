---
type: definition
kind: object
family: loss
summary: "A margin loss on the distances of an anchor to a positive and a negative example."
axis: objective
source: "[[schroff2015facenet]]"
locator: "Section 3.1, Equation (3)"
task: contrastive
proper-scoring-rule:
review: draft
---

The **triplet loss** is a margin loss on an embedding $f(x) \in \mathbb{R}^m$ constrained to the unit sphere, $\lVert f(x) \rVert_2 = 1$. For an anchor $x$, a positive example $x'$ of the same identity and a negative example $x''$ of another identity, it asks that the anchor be closer to the positive than to the negative by at least a margin $\alpha$:

$$\mathcal{L} = \sum_{(x, x', x'') \in \mathcal{T}} \left[ \lVert f(x) - f(x') \rVert^2 - \lVert f(x) - f(x'') \rVert^2 + \alpha \right]_+,$$

where $\mathcal{T}$ is the set of triplets and the bracket is the positive part, $\max(0, \cdot)$. A triplet whose positive is already closer than the negative by the margin contributes nothing to the sum.

> [!notation]
> - $\mathcal{T}$ — the set of triplets $(x, x', x'')$ of an anchor, a positive example and a negative example.
> - $\alpha$ — the margin by which the anchor must be closer to the positive than to the negative.

```quote
The embedding is represented by $f(x)\in\mathbb{R}^{d}$. It embeds an image $x$
into a $d$-dimensional Euclidean space. Additionally, we constrain this
embedding to live on the $d$-dimensional hypersphere, i.e. $\|f(x)\|_{2}=1$. This loss is motivated in [19] in
the context of nearest-neighbor classification. Here we want to ensure that an
image $x_{i}^{a}$ (anchor) of a specific person is closer to all other
images $x_{i}^{p}$ (positive) of the same person than it is to any image
$x_{i}^{n}$ (negative) of any other person. This is visualized in
Figure 3.

Thus we want,

$\displaystyle\|f(x_{i}^{a})-f(x_{i}^{p})\|_{2}^{2}+\alpha$
$\displaystyle<\|f(x_{i}^{a})-f(x_{i}^{n})\|_{2}^{2}\;,$

(1)

$\displaystyle\>\forall\left(f(x_{i}^{a}),f(x_{i}^{p}),f(x_{i}^{n})\right)\in\mathcal{T}\;.$

(2)

where $\alpha$ is a margin that is enforced between positive and negative
pairs. $\mathcal{T}$ is the set of all possible triplets in the training set
and has cardinality $N$.

The loss that is being minimized is then $L=$

$$\sum_{i}^{N}\left[\left\|f(x_{i}^{a})-f(x_{i}^{p})\right\|_{2}^{2}-\left\|f(x_{i}^{a})-f(x_{i}^{n})\right\|_{2}^{2}+\alpha\right]_{+}\;.$$
```

## Remarks

- The source writes the embedding as `f(x)\in\mathbb{R}^{d}`, with `d` its dimension, and the objective as `L`, summed over its `N` triplets. This note writes $m$ for the dimension, because $d$ is the input dimension in the wiki, writes the sum over the set $\mathcal{T}$ instead of over an index, and writes $\mathcal{L}$ as a sum over the triplets where the wiki's symbol usually stands for an average.
- The source describes the loss as a triplet-based loss based on LMNN, the method of its reference [19] for distance metric learning in nearest-neighbor classification, and says that the loss is motivated in that context (Sections 1 and 3.1).
- The source sets the margin to 0.2 and selects the triplets online from mini-batches, choosing triplets that violate the constraint because the others do not contribute (Sections 3.2 and 3.3); the selection is a part of training, not of the loss.
