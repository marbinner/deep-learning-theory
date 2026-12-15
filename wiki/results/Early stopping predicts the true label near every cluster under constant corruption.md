---
type: result
summary: On a clusterable dataset with a constant fraction of corrupted labels per cluster, an early-stopped one-hidden-layer network predicts the true label near every cluster center, and its weights stay near the initialization.
rigor: proved
kind: theorem
provenance: published
source: "[[li2019gradient]]"
locator: "Theorem 2.2"
assumes: ["[[Clusterable inputs with separated class labels]]", "[[Corruption on a fraction of the labels of every cluster]]", "[[Squared loss]]", "[[Gradient descent (definition)]]", "[[Gaussian initialization of the weights of a single-layer network]]", "[[Early stopping of an iterative algorithm]]", "[[Step size of order the inverse square of the norm of the cluster centers over the sample size]]", "[[Width above the fourth power of the number of clusters over the cluster eigenvalue]]"]
uses: ["[[Ground-truth label function]]", "[[One-hidden-layer network with a fixed readout]]"]
about: ["[[Cost of fitting corrupt labels]]"]
models: ["[[Two-layer network]]"]
independent-of: [regime]
review: draft
---

Let the training inputs be a [[Clusterable inputs with separated class labels|clusterable dataset]]: unit-norm inputs in $N_{\mathrm{cl}}$ balanced clusters of radius $\varepsilon_0$ around centers $c_1, \dots, c_{N_{\mathrm{cl}}}$, every cluster carrying one of $\bar N \le N_{\mathrm{cl}}$ class labels that differ by at least $\delta$, and clusters of different classes at least $2\varepsilon_0$ apart. Let the observed labels be a [[Corruption on a fraction of the labels of every cluster|corrupted version]] of it: at most a fraction $\rho$ of the labels of every cluster reassigned to another class value. Let the model be a [[One-hidden-layer network with a fixed readout]] with $m$ hidden units, a fixed readout $v$ whose entries are $\pm 1/\sqrt m$, and an activation with $|\varphi(0)|, |\varphi'(z)|, |\varphi''(z)| \le \Gamma$. Train by [[Gradient descent (definition)|gradient descent]] on the [[Squared loss|squared loss]] from a [[Gaussian initialization of the weights of a single-layer network|Gaussian initialization]] $W_0$ with independent standard normal entries, with the learning rate of [[Step size of order the inverse square of the norm of the cluster centers over the sample size]], with the width of [[Width above the fourth power of the number of clusters over the cluster eigenvalue]], and with the input noise and the corruption level bounded by $\varepsilon_0 \le \tilde c_\Gamma \delta \lambda_{\min}(C)^2 / N_{\mathrm{cl}}^2$ and $\rho \le \delta/8$, where $C$ is the matrix of the cluster centers and $\lambda_{\min}(C)$ the smallest eigenvalue of the neural net cluster covariance of Definition 2.1 of [[li2019gradient]]. Then with probability at least $1 - 3/N_{\mathrm{cl}}^{100} - N_{\mathrm{cl}} \exp(-100d)$, after $t_{\mathrm{stop}} = c_\Gamma \lVert C \rVert^2 / \lambda_{\min}(C)$ steps the network predicts the [[Ground-truth label function]] at every input within $\varepsilon_0$ of a cluster center:

$$\arg\min_{\alpha_\ell : 1 \le \ell \le \bar N} \left| f(W_{t_{\mathrm{stop}}}, x) - \alpha_\ell \right| = \tilde y(x),$$

and for every step $t \le t_{\mathrm{stop}}$ the distance to the initialization stays bounded,

$$\lVert W_t - W_0 \rVert_{\mathrm{F}} \le \bar C_\Gamma \left( \sqrt{\frac{N_{\mathrm{cl}}}{\lambda_{\min}(C)}} + \frac{N_{\mathrm{cl}}^2}{\lambda_{\min}(C) \lVert C \rVert^2} \, t\, \varepsilon_0 \right).$$

> [!notation]
> - $\varepsilon_0$ — the radius of the clusters around their centers, the input noise level.
> - $\delta$ — the separation of the class labels.
> - $\rho$ — the fraction of the labels of every cluster that carry a reassigned label.
> - $N_{\mathrm{cl}}$ — the number of clusters; $\bar N$ — the number of classes.
> - $C$ — the matrix of the cluster centers, the $N_{\mathrm{cl}} \times d$ matrix whose rows are $c_1, \dots, c_{N_{\mathrm{cl}}}$; $\lVert C \rVert$ — its largest singular value.
> - $\mathrm{F}$ — the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.
> - $g$ — a standard normal vector in $\mathbb{R}^d$.
> - $\Gamma$ — the bound on $|\varphi(0)|$, $|\varphi'|$ and $|\varphi''|$.
> - $t_{\mathrm{stop}}$ — the number of steps after which the prediction is correct near every cluster.

```quote
Then as long as $\varepsilon_{0}\leq\widetilde{c}_{\Gamma}\delta\lambda({\bm{C}})^{2}/K^{2}$ and $\rho\leq\frac{\delta}{8}$ with probability at least $1-3/K^{100}-Ke^{-100d}$, after $T=c_{\Gamma}\frac{\|{\bm{C}}\|^{2}}{\lambda({\bm{C}})}$ iterations, the neural network $f(\bm{W}_{T},\cdot)$ found by gradient descent predicts the true label function $\tilde{y}(\bm{x})$ per Definition 1.3 for all input $\bm{x}\in\mathbb{R}^{d}$ that lie within $\varepsilon_{0}$ neighborhood of a cluster center $\bm{c}_{1},\dots,\bm{c}_{K}$

$\displaystyle\arg\min_{\alpha_{\ell}:1\leq\ell\leq\bar{K}}|f(\bm{W}_{T},\bm{x})-\alpha_{\ell}|=\widetilde{y}(\bm{x}).$

(2.1)

Eq. (2.1) applies to all training samples. Finally, for all $0\leq\tau\leq T$, the distance to initialization obeys

$$\|{\bm{W}_{\tau}-{\bm{W}}_{0}}\|_{F}\leq\bar{C}_{\Gamma}\left(\sqrt{\frac{K}{\lambda(C)}}+\frac{K^{2}}{\lambda(C)\|{\bm{C}}\|^{2}}\tau\varepsilon_{0}\right).$$
```

## Proof

In [[li2019gradient]], Theorem 2.2, with the exact statement and proof as Theorem 8.13 in its Section 8.3; the theorem there keeps the logarithmic terms and the dependencies on $\Gamma$ that the informal statement drops. The proof linearizes the residual around the initialization, uses the bimodal singular structure of the network Jacobian on a clusterable dataset — the clean residual lies in the large singular subspace and the corruption in the small one — and controls the perturbation of the Jacobian while the weights stay near $W_0$.

## Remarks

- **The source's symbols.** The source writes the number of clusters as `K`, the number of classes as `\bar{K}`, the corruption level as `\rho`, the input noise as `\varepsilon_0`, the label separation as `\delta`, the cluster-center matrix as `\bm{C}`, its minimum cluster eigenvalue as `\lambda(\bm{C})`, the hidden width as `k`, the activation as `\phi` and the iteration count as `\tau` or `T`; this note writes the counts $N_{\mathrm{cl}}$ and $\bar N$ to keep $K$ free for a kernel, the width $m$, the activation $\varphi$, the stopping step $t_{\mathrm{stop}}$, and keeps the other letters. The source states Theorem 2.2 as a simplified version of Theorem 8.13, "slightly simplified by ignoring logarithmic terms and precise dependencies on $\Gamma$".
- **What the conclusion says.** The prediction is correct at every point within $\varepsilon_0$ of a cluster center, which the source says can be viewed as the test data because it is the support of the input distribution; applied to the training samples it says the corrupted labels are removed: the network's prediction is the ground-truth label of every training input. The conclusion is about the labels predicted near the clusters, not about a decision boundary measured between them.
- **How much corruption.** The bound $\rho \le \delta/8$ allows a constant fraction of the labels of every cluster to be wrong, so the total number of corrupted labels is at most of order $n/\bar N$: the source says the result "is independent of number of clusters and only depends on number of classes", and leaves improving it to the order of $n$ corrupted labels as a future direction (Section 2).
- **What it does not say.** It is one hidden layer with a fixed readout, a deterministic dataset with balanced clusters, and a step size and a width the statement fixes; it does not cover deeper networks, stochastic gradient descent, or data that is not clusterable, and the authors list those extensions as future work (Section 4). It says nothing about the test error away from the clusters.
- **The companion lower bound.** [[Fitting one corrupted label close to a clean one moves the weights far from the initialization]] is the other half of the source's account: a fit that reproduces a corrupted label near a clean one must stray from the initialization by at least the label separation over the input noise.
- **The regime is not a condition of the theorem.** The statement is proved at fixed sizes: the dataset is a deterministic finite sample, the width is the bound of [[Width above the fourth power of the number of clusters over the cluster eigenvalue]], and the sample size enters only through the step size of [[Step size of order the inverse square of the norm of the cluster centers over the sample size]]. No limit in $n$, $d$ or the width is taken, so no condition on the regime is named; the source states no asymptotic version of the theorem.