---
type: definition
kind: procedure
axis: algorithm
summary: A compression procedure that keeps a subset of the weights, replaces each kept weight by an entry of a small codebook, and stores the subset and the codebook indices.
source: "[[zhou2019imagenet]]"
locator: "Section 4.1"
review: draft
---

**Pruning and quantization compression** is a compression procedure for a network with $p$ weights whose output is a triplet $(\mathcal{I}, \mathcal{C}, u)$: a set $\mathcal{I} \subseteq [p]$ of the indices of the weights that are kept, a codebook $\mathcal{C}$ of real values, and a vector $u = (u_1, \dots, u_k)$ of codebook indices, one for each kept weight. The triplet decodes to the weight vector $\theta$ with

$$\theta_i = \begin{cases} v_{u_j} & \text{if } i = \mathcal{I}_j, \\ 0 & \text{otherwise}, \end{cases}$$

so that the weights outside $\mathcal{I}$ are set to zero and each kept weight is replaced by an entry of the codebook. The description length of the compressed network counts the indices in $\mathcal{I}$, the codebook and the indices $u$; the entries of $\mathcal{I}$ are often stored as differences and compressed further.

```quote
We assume that the output of the compression procedure is a triplet $(S,C,Q)$, where ${S=\{s_{1},\dotsc,s_{k}\}\subseteq\{1,\dotsc,p\}}$ denotes the location of the non-zero weights, ${C=\{c_{1},\dotsc,c_{r}\}\subseteq\mathbb{R}}$ is a codebook, and ${Q=(q_{1},\dotsc,q_{k}),q_{i}\in\{1,\dotsc,r\}}$ denotes the quantized values. Most state-of-the-art compression schemes can be formalized in this manner
```

> [!notation]
> - $\mathcal{I}$ — the set of indices of the weights that are kept: the non-zero coordinates of the decoded weight vector.
> - $\mathcal{C}$ — the codebook: the set of real values that a kept weight can take.
> - $v$ — an entry of the codebook.
> - $u$ — the vector of codebook indices, one for each kept weight.

## Remarks

- The source writes the index set as `S`, the codebook as `C` and the index vector as `Q`; here they are $\mathcal{I}$, $\mathcal{C}$ and $u$, because $S$ is the training sample in this wiki's notation and upper-case letters are matrices.
- The procedure is the compression step of the source's experiments: it prunes the network and quantizes the surviving weights with a codebook, then stores the locations in compressed sparse row format with arithmetic compression. The source says that most state-of-the-art compression schemes can be written in this form.
- The procedure fixes no pruning rule and no codebook: which weights are kept and which values the codebook holds are the choice of the compression algorithm, and the source's own choice is described in its Section 5.
- The decoded weight vector is what the source's compression produces and what its bound is about, through the stochastic perturbation of it, not the trained weight vector: the compression is lossy, and the source reports the validation accuracy of the pruned model.
