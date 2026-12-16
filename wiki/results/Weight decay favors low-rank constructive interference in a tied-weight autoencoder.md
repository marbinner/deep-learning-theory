---
type: result
summary: Because a rank-m projection has squared weight norm m while feature-by-feature filtering needs norm scaling with the feature count, weight decay with a tight bottleneck favors low-rank constructive interference.
rigor: heuristic
provenance: published
source: "[[prieto2026from]]"
locator: "Section 3.1"
assumes: ["[[Tied-weight autoencoder]]", "[[Squared reconstruction error of a tied-weight autoencoder]]", "[[Approximately low-rank feature covariance]]", "[[Weight decay on the tied weight matrix]]", "[[Bottleneck much smaller than the number of features]]"]
independent-of: [target, initialization]
shows: ["[[Linear superposition]]"]
models: ["[[Toy model of superposition]]"]
review: draft
---

Consider a [[Tied-weight autoencoder]] with rectified output, sparse features, a bottleneck much smaller than the number of features, approximately low-rank feature covariance, and training with weight decay. Two ways to reconstruct correlated features have different squared weight norms:

- In the interference-filtering solution, each represented feature direction has approximately unit norm so that its signal survives, and the ReLU and a negative bias suppress interference; the squared Frobenius norm of the encoder then scales with the number of represented features, about $d$.
- In the constructive-interference solution, reconstruction projects onto an $m$-dimensional low-rank subspace with orthogonal projector $P=E^\top E$ of rank $m$. Its squared Frobenius norm is

$$\lVert E \rVert_{\mathrm{F}}^2 = \operatorname{tr}(P) = m < d.$$

Weight decay favors smaller weight norm, so with a tight bottleneck it biases even the rectified model toward the low-rank solution that uses constructive interference, provided that solution reconstructs the data well enough. The source presents this as a norm argument rather than a proved theorem about all training trajectories.

```quote
For models trained on real data with weight decay, the interference-filtering and constructive-interference solutions have different norm requirements. In the standard sparse-feature setting, recovering each feature while relying on a ReLU to suppress interference requires feature directions with approximately unit norm, so the canonical interference-filtering solution has $\|\mathbf{W}\|_{F}^{2}$ scaling with the number of represented features, i.e. $\|\mathbf{W}\|_{F}^{2}\approx d$. By contrast, when reconstruction is achieved by projecting onto an $m$-dimensional low-rank subspace, the optimal linear solution is a rank-$m$ projector $P=\mathbf{W}^{\top}\mathbf{W}$, for which [...] Thus, weight decay combined with tight bottlenecks ($m\ll d$) biases even non-linear models toward solutions that exploit low-rank structure, since these can achieve accurate reconstruction with substantially smaller weight norm.
```

> [!notation]
> - $E$ — the encoder matrix of the autoencoder.
> - $P$ — the rank-$m$ orthogonal projection matrix $E^\top E$ of the low-rank reconstruction.
> - $\mathbf{W}$ — the source's encoder matrix, written $E$ in this note.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot\rVert_{\mathrm{F}}$.

## Derivation

The source compares the norm required by the two mechanisms (Section 3.1). For filtering, maintaining unit signal per represented feature requires feature directions of norm about one, so $\lVert E\rVert_{\mathrm{F}}^2$ scales with the number of features, about $d$. For a rank-$m$ projection, $P=E^\top E$ is a projector of rank $m$ and the squared Frobenius norm of $E$ equals the trace of $P$, which is $m$. Weight decay penalizes squared parameter norm, so its preference between the two solutions is the comparison $m<d$. The source takes this norm preference to explain why weight decay favors linear superposition in nonlinear autoencoders; it does not prove that gradient descent converges to the low-norm solution.

## Remarks

- This is a heuristic norm comparison, not a convergence theorem: the source says that when the covariance is only approximately low-rank both mechanisms can operate together, with the ReLU and negative bias suppressing residual false positives (Section 3.1).
- The result concerns the squared norm of the tied weight matrix; the source does not derive the exact stationary points of the regularized rectified model or state how large the decay must be to select the low-rank solution. The source's experiments report a decay value of $4$ compared with no decay.
