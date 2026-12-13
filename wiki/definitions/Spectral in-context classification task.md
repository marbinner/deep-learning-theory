---
type: definition
kind: object
summary: A multiclass in-context learning task whose $K$ class centers are a fixed-spectrum matrix with Haar-random singular vectors, and whose inputs are those centers plus isotropic Gaussian noise.
source: "[[yoon2026transformers]]"
locator: "Definition 2.1"
axis: data
review: draft
---

For a given spectrum $\mathrm{S} = \operatorname{diag}(\varsigma_1, \dots, \varsigma_K) \in \mathbb{R}^{K \times d}$ with $K \le d$, a label allocation $s_k$ of $n$ context examples across $K$ classes ($\sum_k s_k = n$), and a query class $k^\star \in [K]$, the distribution $\mathcal{D}(\mathrm{S}, \{s_k\}_{k=1}^K, k^\star)$ over [[In-context learning|in-context learning]] tasks is:

1. Exactly $s_k$ of the $n$ context examples belong to class $k$; the query label is independent of the allocation.
2. The class-center matrix $C = U \mathrm{S} V^\top \in \mathbb{R}^{K \times d}$ has rows $\mu_k^\top$ that are the class centers: the singular value matrix $\mathrm{S}$ is prescribed, and the singular vector matrices $U \in \mathbb{R}^{K \times K}$ and $V \in \mathbb{R}^{d \times d}$ are drawn independently and uniformly from the orthogonal groups.
3. The input of an example with one-hot label $y^{(j)} = q_{k(j)}$ is $x^{(j)} = C^\top y^{(j)} + z^{(j)} = \mu_{k(j)} + z^{(j)}$, with isotropic Gaussian noise $z^{(j)} \sim \mathcal{N}(0, I_d)$ drawn independently across examples.

For fixed spectra, training draws $\mathrm{N}$ i.i.d. tasks indexed by $\mathrm{i}$, each $\sim \mathcal{D}(\mathrm{P}, \{s_\star\}^K, k^\star_\mathrm{i})$ with balanced prompts and a fixed training spectrum $\mathrm{P} = \operatorname{diag}(\sigma_1, \dots, \sigma_K)$, and a test task is drawn from $\mathcal{D}(\mathrm{L}, \{s_k\}_{k=1}^K, k^\star)$, where the spectrum $\mathrm{L} = \operatorname{diag}(\lambda_1, \dots, \lambda_K)$ may differ from $\mathrm{P}$ and the allocation may be unbalanced.

> [!notation]
> - $s_k$ — the number of context examples of class $k$; $n$ — the total number of context examples; $s_\star$ — the number per class in a balanced prompt.
> - $\mathrm{S}$ — the prescribed spectrum of a task: the diagonal matrix of $K$ singular values.
> - $C$ — the class-center matrix of a task, whose rows are the class centers.
> - $U$, $V$ — the left and right singular vector matrices of $C$, drawn uniformly from the orthogonal groups.
> - $\mu_k$ — the center of class $k$: the $k$-th row of $C$, transposed.
> - $k^\star$ — the true class of the query; $K$ — the number of classes.
> - $q_k$ — the one-hot label of class $k$: the $k$-th standard basis vector; the source writes it `${\mathbf{e}}_{k}`.
> - $\varsigma_k$ — the $k$-th singular value of the prescribed spectrum of a task.
> - $\mathrm{N}$ — the number of training tasks; $\mathrm{i}$ — the index of a training task.
> - $z^{(j)}$ — the noise of the $j$-th example, isotropic Gaussian.
> - $\mathrm{L}$ — the spectrum of the class centers of the test task.
> - $\mathrm{P}$ — the spectrum of the class centers of the training tasks.

```quote
There are $S_{k}$ context examples belonging to class $k$. [...] Construct a class-center matrix $\bm{M}\in\mathbb{R}^{K\times d}$ whose rows correspond to class centers: $\displaystyle\bm{M}=\bm{U}\bm{D}\bm{V}^{\top},$ where we sample the left and right singular vector matrices $\bm{U}\in\mathbb{R}^{K\times K},~\bm{V}\in\mathbb{R}^{d\times d}$ independently and uniformly at random from the set of orthogonal matrices of the corresponding dimensions. [...] Given label ${\bm{y}}^{(j)}$, generate the corresponding input vector according to $\displaystyle\bm{x}^{(j)}=\bm{M}^{\top}\bm{y}^{(j)}+\bm{z}^{(j)}=\bm{\mu}_{k(j)}+\bm{z}^{(j)},$ where the noise vectors $\bm{z}^{(j)}\sim\mathcal{N}(\bm{0},\bm{I}_{d})$ are independently sampled across $j$
```

## Remarks

- The source writes the class-center matrix as `M`, the spectrum of a task as `D`, the training and test spectra as `\Sigma` and `\Lambda`, the label counts as `S_k`, the number of training tasks as `B`, the one-hot label as `${\mathbf{e}}_{k}` and the noise as `z`, and it indexes the training tasks with a Greek letter the wiki gives to the delay of a reinforcement-learning target network. This note writes the matrix `C`, the spectra `\mathrm{S}`, `\mathrm{P}` and `\mathrm{L}`, the counts $s_k$, the tasks `\mathrm{N}` and the one-hot label $q_k$, because the letters the source uses are taken elsewhere in the wiki.
- The generator is the multiclass version of the binary direction-based sampling of Frei and Vardi (2025) and Magen and Vardi (2025), which draw a single reference vector uniformly from the hypersphere: for an i.i.d. Gaussian matrix the singular vector matrices are uniform on the orthogonal groups and independent of the singular values, so the spectrum $\mathrm{S}$ is a free control on the anisotropy of the class centers, which the binary case has no room for.
- The [[Stable rank of a matrix|stable rank]] of the test spectrum is what the generalization results of [[yoon2026transformers]] read: it is large when the energy of the class centers is spread over many directions and small when a few directions carry it.