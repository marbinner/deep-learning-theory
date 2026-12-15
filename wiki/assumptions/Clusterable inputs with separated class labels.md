---
type: assumption
summary: The inputs lie in balanced clusters of small radius around unit-norm centers, and the centers of different classes are at least twice the radius apart, with class labels separated by at least delta.
axis: [data, target]
source: "[[li2019gradient]]"
locator: "Definition 1.1"
review: draft
---

A **clusterable dataset** of size $n$ is a set of input–label pairs $\{(x_i, y_i)\}_{i=1}^n \in \mathbb{R}^d \times \mathbb{R}$ with:

- unit-norm inputs, $x_i$ belonging to one of $N_{\mathrm{cl}}$ clusters with center $c_\ell$, a unit-norm vector, and $\lVert x_i - c_\ell \rVert \le \varepsilon_0$ for every point of the cluster;
- balanced clusters, $c_{\mathrm{low}} \frac{n}{N_{\mathrm{cl}}} \le n_\ell \le c_{\mathrm{up}} \frac{n}{N_{\mathrm{cl}}}$ for two constants $0 < c_{\mathrm{low}} < c_{\mathrm{up}}$;
- $\bar N \le N_{\mathrm{cl}}$ classes, each cluster carrying one class label $\alpha_\ell \in [-1, 1]$, all points of one cluster carrying the same label and a class able to hold several clusters, with the labels separated, $|\alpha_r - \alpha_s| \ge \delta$ for $r \ne s$;
- clusters of different classes at least $2\varepsilon_0$ apart, $\lVert c_\ell - c_{\ell'} \rVert \ge 2\varepsilon_0$ whenever they belong to different classes.

The number of classes is bounded by the separation, $\bar N \le \frac{2}{\delta} + 1$. The model allows several clusters to carry one label, so the data need not be linearly separable.

> [!notation]
> - $N_{\mathrm{cl}}$ — the number of clusters; $n_\ell$ — the number of points in cluster $\ell$.
> - $r$, $s$ — indices over the classes.
> - $c_\ell$ — the center of cluster $\ell$, a unit-norm vector.
> - $\varepsilon_0$ — the radius of the clusters around their centers, the input noise level.
> - $\alpha_\ell$ — the class label of cluster $\ell$, one of $\bar N$ values.
> - $\delta$ — the separation of the class labels.
> - $\bar N$ — the number of classes, $\bar N \le N_{\mathrm{cl}}$.
> - $c_{\mathrm{low}}$, $c_{\mathrm{up}}$ — the two constants of the balance condition, $0 < c_{\mathrm{low}} < c_{\mathrm{up}}$.

```quote
A clusterable dataset of size $n$ consisting of input/label pairs $\{(\bm{x}_{i},y_{i})\}_{i=1}^{n}\in\mathbb{R}^{d}\times\mathbb{R}$ is described as follows. The input data have unit Euclidean norm and originate from $K$ clusters with the $\ell$th cluster containing $n_{\ell}$ data points. [...] The input data points $\bm{x}$ that belong to the $\ell$-th cluster obey $\left\|\bm{x}-\bm{c}_{\ell}\right\|_{\ell_{2}}\leq\varepsilon_{0}$, with $\varepsilon_{0}>0$ denoting the input noise level. [...] All the elements of the same cluster belong to the same class and hence have the same label. However, a class can contain multiple clusters. Finally, the labels/classes are separated in the sense that

$\displaystyle|\alpha_{r}-\alpha_{s}|\geq\delta\quad\text{for}\quad r\neq s,$

(1.1)

with $\delta>0$ denoting the label separation and for any two clusters $\ell,\ell^{\prime}$ belonging to two different classes we have $\left\|\bm{c}_{\ell}-\bm{c}_{\ell^{\prime}}\right\|_{\ell_{2}}\geq 2\varepsilon_{0}$.
```

## Remarks

- The source writes the number of clusters as `K`, the number of classes as `\bar{K}`, the cluster radius as `\varepsilon_{0}`, the label separation as `\delta`, the class labels as `\alpha_{\ell}` and the balance constants as `c_{low}` and `c_{up}`; this note writes the counts $N_{\mathrm{cl}}$ and $\bar N$ to keep $K$ free for a kernel, and keeps the other letters.
- The dataset is deterministic: the points and their labels are given, and the randomness of the setting is in the initialization and the noise draws of the theorems, not in the data.
- The balance of the clusters is "for ease of exposition rather than a particular challenge arising in the analysis" (Section 1.2 of [[li2019gradient]]).
- This is a condition on the inputs and the labels together: it fixes the geometry of the data and the rule that assigns a label to a cluster, so its `axis` names both `data` and `target`.