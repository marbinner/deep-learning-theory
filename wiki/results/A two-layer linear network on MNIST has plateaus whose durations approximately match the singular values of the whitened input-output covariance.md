---
type: result
summary: On binary MNIST tasks a width-1000 two-layer linear network trained from a tiny initialization shows plateaus whose durations approximately match the first singular values of the whitened input-output covariance.
rigor: empirical
provenance: published
source: "[[zhang2026saddle]]"
locator: "Appendix B.1, Figure 3, Table 1, and Appendix G.3, Lemma 6"
assumes: ["[[MNIST]]", "[[Squared loss]]", "[[Small initialization of the weights]]"]
unreported: [algorithm, regime]
shows: ["[[Simplicity-to-complexity learning order]]"]
about: ["[[Learning order from the data distribution]]"]
supports: ["[[A two-layer linear network learns one rank at a time ordered by the whitened input-output covariance]]"]
models: ["[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

On [[MNIST]], the source trains two-layer fully connected linear networks of hidden width 1000 on binary classification of digit pairs (0/1, 0/8, 5/7, 3/5), with two-dimensional one-hot targets, the [[Squared loss]], batch size 64, learning rate 0.01 and weights initialized independently from $\mathcal{N}(0, 10^{-12})$; the source names no optimizer for this experiment, and the gradient flow of its theory is the small-learning-rate limit of what it runs. The training loss falls in stages: the loss stays on a plateau, then drops abruptly as the first-layer weight matrix grows a singular value. The source identifies the first singular values of the empirical input-output cross-covariance matrix $\Sigma_{\mathrm{yx}}$ and of $(I - e_1 e_1^\top) \Sigma_{\mathrm{yx}}$ — the same matrix with the whitened top direction projected out, $e_1$ being the first eigenvector of the whitened matrix $\Sigma_{\mathrm{yx}} \Sigma_{\mathrm{xx}}^{-1} \Sigma_{\mathrm{yx}}^\top$ — as the singular values governing the duration of the first and second plateaus. The sizes of these singular values approximately match the durations of the plateaus in Figure 3, and the intermediate plateau is longer when the two digits are harder to distinguish (digits 3/5 than 0/1).

```quote
The abrupt drop in loss also coincides with the growth of a singular value of the first-layer weight matrix, implying that an increase in the effective width can explain the observed dynamics. We show the singular values governing the duration of the first and second plateaus of the linear network dynamics in Table 1, which are the first singular values of ${\bm{\Sigma}}_{yx}$ and $({\bm{I}}-{\bm{e}}_{1}{\bm{e}}_{1}^{\top}){\bm{\Sigma}}_{yx}$, respectively. Here ${\bm{e}}_{1}$ is the first eigenvector of the matrix ${\bm{\Sigma}}_{yx}{\bm{\Sigma}}_{xx}^{-1}{\bm{\Sigma}}_{yx}^{\top}$; see Lemma 6. The sizes of the singular values approximately match the duration of the plateaus in Figure 3.
```

> [!notation]
> - $\Sigma_{\mathrm{yx}}$ — the empirical input-output cross-covariance matrix of the training pairs, the average of the outer product of the label and the input; the source writes it `\Sigma_{yx}`.
> - $\Sigma_{\mathrm{xx}}$ — the empirical input covariance matrix of the training inputs; the source writes it `\Sigma_{xx}`.
> - $e_1$ — the first eigenvector of the whitened matrix $\Sigma_{\mathrm{yx}} \Sigma_{\mathrm{xx}}^{-1} \Sigma_{\mathrm{yx}}^\top$, ordered by its eigenvalue; the source writes it `e_1`.

## Method

The source does not name the optimizer for this experiment; its details give the batch size, the learning rate and the initialization. It reads off the training-loss curves of Figure 3, from which the durations of the plateaus are measured. It computes the singular values of Table 1 from the data of each binary task and compares their sizes with the plateau durations; the agreement is stated to be approximate. The matrix $\Sigma_{\mathrm{yx}} \Sigma_{\mathrm{xx}}^{-1} \Sigma_{\mathrm{yx}}^\top$ and its eigenvectors characterize all the fixed points of the linear-network dynamics (Lemma 6, Appendix G.3).

## Remarks

- The source itself reads the measurement as consistent with its own theory — the growth of the first and second singular values of the first-layer weight matrix coincides with the first and second abrupt drops in the training loss (Figure 3, Appendix B.1) — and does not connect it to any other conjecture. The reading of this measurement as evidence for [[A two-layer linear network learns one rank at a time ordered by the whitened input-output covariance|the conjecture of kunin2025alternating]] is the writer's, and the `supports` relation records that reading: the setting is two-layer fully connected linear networks from a tiny initialization, where the ordering statistic of the conjecture — the eigenvectors of the whitened matrix $\Sigma_{\mathrm{yx}} \Sigma_{\mathrm{xx}}^{-1} \Sigma_{\mathrm{yx}}^\top$ — fixes, through the singular value of $(I - e_1 e_1^\top) \Sigma_{\mathrm{yx}}$, the duration of the second plateau. The source never mentions that conjecture, never writes the whitened matrix as an ordering statistic, and does not relate its plateau durations to a rank-by-rank sequence.
- What the reading does not establish: the match is approximate; the experiment has neither the linear teacher of [[General Gaussian input covariance]] nor the vanishing-initialization limit of the conjecture, the initialization being fixed at $10^{-12}$; and the experiment is on pairs of MNIST digits, which are binary classification tasks, not on Gaussian inputs of a linear teacher.
- The source's proved theory orders the early phase by the singular values of the input-output correlation matrix computed on the hidden activations (Theorem 4); the whitened matrix enters through Lemma 6, which characterizes all the fixed points, and through the plateau-duration measurement above. The source's own Remark 2 leaves open which fixed point of a given effective width the dynamics approaches at each stage.
- The ReLU networks of the same figure show the same plateaus, and the same coincidence of the growth of the first and second singular values of the first-layer weight matrix with the abrupt drops in the training loss (Figure 3); the singular values of Table 1 are stated for the linear network.