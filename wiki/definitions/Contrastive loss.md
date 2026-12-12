---
type: definition
kind: object
family: loss
aliases: [Contrastive loss function]
summary: The pairwise loss that pulls the embeddings of a positive pair together and pushes those of a negative pair apart, beyond a margin.
axis: objective
source: "[[wu2017sampling]]"
locator: "Section 3"
task: contrastive
proper-scoring-rule:
review: draft
---

A **contrastive loss** is a loss on pairs of examples rather than on single examples: it pulls the embeddings of a positive pair together and pushes the embeddings of a negative pair apart, but a negative pair contributes nothing once its embeddings are further apart than a margin. With an embedding $f(x_i)$ of an example $x_i$, the loss of a pair of examples $i$ and $j$ is

$$\ell_{\mathrm{contrast}}(i, j) = y_{ij} D_{ij}^2 + (1 - y_{ij}) \max\bigl(0, \alpha - D_{ij}\bigr)^2, \qquad D_{ij} = \lVert f(x_i) - f(x_j) \rVert,$$

where $D_{ij}$ is the distance between the two embeddings, $y_{ij} = 1$ for a positive pair and $y_{ij} = 0$ for a negative one, and $\alpha$ is the margin, one constant for all negative pairs. The risk is the sum of this loss over all pairs, which the source finds computationally infeasible to optimize; in training the source samples the pairs of a batch. A positive pair contributes the square of its distance at every distance, so it is pulled together however far apart it is; a negative pair contributes only while its distance is below the margin.

> [!notation]
> - $\ell_{\mathrm{contrast}}(i, j)$ — the contrastive loss of the pair of examples $i$ and $j$.
> - $D_{ij}$ — the distance between the embeddings of examples $i$ and $j$: the Euclidean distance between the outputs of the network.
> - $\alpha$ — the margin: the distance above which a negative pair contributes nothing to the loss.

```quote
Let $f(x_{i})$ be an embedding of a datapoint $x_{i}\in\mathbb{R}^{N}$, where $f:\mathbb{R}^{N}\to\mathbb{R}^{D}$ is a differentiable deep network with parameters $\Theta$. [...] Formally we define the distance between two datapoints as $D_{ij}:=\|f(x_{i})-f(x_{j})\|$, where $\|\cdot\|$ denotes the Euclidean norm. For any positive pair of datapoints $y_{ij}=1$ this distance should be small, and for negative pair $y_{ij}=0$ it should be large. The contrastive loss directly optimizes this distance by encouraging all positive distances to approach $0$, while keeping negative distances above a certain threshold: $\displaystyle\ell^{\mathrm{contrast}}(i,j):=y_{ij}D_{ij}^{2}+(1-y_{ij})\left[\alpha-D_{ij}\right]_{+}^{2}.$ One drawback of the contrastive loss is that we have to select a constant margin $\alpha$ for all pairs of negative samples.
```

## Remarks

- The source writes the per-pair loss as `\ell^{contrast}(i,j)`; this note writes it $\ell_{\mathrm{contrast}}(i,j)$, because the wiki's $\ell$ alone is the loss of one example. The source's `\alpha` is the margin, and this note keeps the letter.
- The source states the loss of one pair and then the risk over all pairs, notes that optimizing the risk is computationally infeasible, and notes that once the network converges most samples contribute in a minor way, as very few of the negative margins are violated; in training the source samples the pairs in a batch (Section 5).
- The source states one drawback of the loss: the margin is one constant for all negative pairs, so visually diverse classes are embedded in the same small space as visually similar ones, and the embedding space does not allow for distortions (Section 3).
- The source attributes the contrastive loss to Hadsell, Chopra and LeCun (2006), its reference [11] (Section 1), and gives it there as the loss that forces all positive images to be close while all negatives are separated by a certain fixed distance.
