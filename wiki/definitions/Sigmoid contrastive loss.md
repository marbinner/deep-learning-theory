---
type: definition
kind: object
family: loss
summary: "The pairwise sigmoid loss of SigLIP: every image-text pair of a batch is scored as a binary classification, with a learnable temperature and bias and no global normalization."
axis: objective
source: "[[zhai2023sigmoid]]"
locator: "Section 3.2"
task: contrastive
proper-scoring-rule:
built-from: "[[Logistic sigmoid]]"
review: draft
---

The **sigmoid contrastive loss** of SigLIP scores every image-text pair of a batch on its own, as a binary classification. The image and the text of the batch are embedded by two models whose outputs are L2-normalized, $u_i$ for the $i$-th image and $v_j$ for the $j$-th text; a pair $(i, j)$ carries the label $\zeta_{ij} = 1$ if the image and the text are paired in the batch and $\zeta_{ij} = -1$ otherwise. On a batch of $N$ pairs the loss is

$$\ell_{\mathrm{SigLIP}} = -\frac{1}{N} \sum_{i=1}^{N} \sum_{j=1}^{N} \log \frac{1}{1 + \mathrm{e}^{\zeta_{ij}\,(-\tau\, u_i \cdot v_j + g)}},$$

the source's own form, where $\tau = \exp(\tau')$ is a learnable temperature with $\tau'$ initialized to $\log 10$ and $g$ a learnable bias initialized to $-10$. Each pair contributes $-\log \sigma\bigl(\zeta_{ij}\,(\tau\, u_i \cdot v_j - g)\bigr)$, the negative logarithm of the [[Logistic sigmoid]] of a margin, which is positive at every pair. The loss processes every image-text pair independently and so needs no global view of the batch for normalization, unlike the softmax contrastive loss; the source says this turns the learning problem into the standard binary classification on the dataset of all pair combinations.

> [!notation]
> - $\ell_{\mathrm{SigLIP}}$ — the sigmoid contrastive loss of the batch.
> - $N$ — the number of image-text pairs in the batch; the source writes `n` in Algorithm 1 and `$|\mathcal{B}|$` in the formula.
> - $u_i$ — the embedding of the $i$-th image of the batch: the output of the image model divided by its Euclidean norm.
> - $v_j$ — the embedding of the $j$-th text of the batch: the output of the text model divided by its Euclidean norm.
> - $\zeta_{ij}$ — the label of the pair $(i, j)$: $1$ if the image and the text are paired, $-1$ otherwise.
> - $\tau$ — the temperature of the loss, $\tau = \exp(\tau')$ with $\tau'$ a learnable parameter initialized to $\log 10$.
> - $g$ — the learnable bias of the loss, initialized to $-10$.

```quote
Instead of the softmax-based contrastive loss, we propose a simpler alternative that does not require computing global normalization factors. [...] with a positive labels for the matching pairs and negative labels for all other pairs. It is defined as follows: $$-\frac{1}{|\mathcal{B}|}\sum_{i=1}^{|\mathcal{B}|}\sum_{j=1}^{|\mathcal{B}|}\underbrace{\log\frac{1}{1+e^{z_{ij}(-t\mathbf{x}_{i}\cdot\mathbf{y}_{j}+b)}}}_{\mathcal{L}_{ij}}$$ where $z_{ij}$ is the label for a given image and text input, which equals 1 if they are paired and $-1$ otherwise. [...] we introduce an additional learnable bias term $b$ similar to the temperature $t$. We initialize $t'$ and $b$ to $\log 10$ and $-10$ respectively. This makes sure the training starts roughly close to the prior and does not require massive over-correction.
```

## Remarks

- The source states the loss of one pair as `\mathcal{L}_{ij}` and averages it over all pairs of the batch with a factor `1/|\mathcal{B}|`; this note writes the same loss $\ell_{\mathrm{SigLIP}}$ for the batch. The source writes the embeddings as bold `x_i` and `y_j`, the label as `z_{ij}`, the temperature as `t` with its learnable parameter `t^{\prime}`, and the bias as `b`; the wiki uses `x` and `y` for the data and its labels, `t` for training time and `b` for the bias vector of a layer, so the note writes the embeddings $u$ and $v$, the label $\zeta$, the temperature $\tau$ with its parameter $\tau'$, and the bias $g$, and keeps the source's letters inside quotes and code.
- Read with the wiki's [[Logistic loss]], each pair contributes the logistic loss of the margin $m_{ij} = \zeta_{ij}(\tau\, u_i \cdot v_j - g)$: $\log\bigl(1 + \mathrm{e}^{\zeta_{ij}(-\tau\, u_i \cdot v_j + g)}\bigr) = -\log \sigma(m_{ij})$, so a pair that is scored with the right sign and a large margin contributes almost nothing. The source does not make this comparison.
- The source states the loss under the assumption that for all images $i$ the text associated with a different image $j$ is not related to $i$, and, vice versa, that the image associated with a different text is not related to it, and notes the assumption is "usually noisy and imperfect" (Section 3).
- The source counts the pairs of a batch in Section 4.8: for a batch size $|\mathcal{B}|$ the batch contains $|\mathcal{B}|$ positive pairs but $|\mathcal{B}|^2 - |\mathcal{B}|$ negative examples, which this note writes $N$ positive and $N^2 - N$ negative for a batch of $N$ pairs.
- Algorithm 1 computes the loss with `t = exp(t_prime)`, L2-normalized embeddings, `logits = dot(zimg, ztxt.T) * t + b`, labels $-1$ off the diagonal and $1$ on it, and `l = -sum(log_sigmoid(labels * logits)) / n`, which per pair is $-\log \sigma\bigl(\zeta_{ij}\,(\tau\, u_i \cdot v_j + g)\bigr)$ — the bias enters with $+\,g$, where the displayed formula of Section 3.2 that this note follows has $-\,g$ inside its exponential, so the two places of the source differ in the sign of the bias where $b \neq 0$. The source presents Algorithm 1 as a pseudocode implementation of the proposed loss (Section 3.2), not as the code it runs; this note follows the displayed formula of Section 3.2.
- The family property `proper-scoring-rule` is left empty: the source says nothing about whether the expectation of this loss is smallest at the true distribution of pairs.