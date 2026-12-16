---
type: assumption
summary: "A graph classification training set is drawn i.i.d. from a class-conditional random graph model: a class is chosen with a prior, a graph size from a distribution, and a graph with features from the class's random graph model."
axis: [data, target]
source: "[[maskey2022generalization]]"
locator: "Section 2.4"
review: draft
---

A graph classification training set $S$ of $n$ examples $((G_i,s_i),y_i)$ is drawn independently and identically distributed from the following distribution. The label $y\in\{1,\dots,\Gamma\}$ is a class chosen with probability $\gamma_j=\mathbb{P}(y=j)$; independently, the number of nodes $N$ is drawn from a discrete distribution $\nu$ on the positive integers; and given $y=j$ and $N$, the labeled graph $(G,s_G)$ with $N$ nodes is drawn from the class's [[Random graph model]] $(\omega^j,s^j)$ on $(\chi^j,\delta_{\chi^j},\mu^j)$.

```quote
In the following, we consider a training data
$\mathcal{T}=\big(\mathbf{x}^{i}=(G^{i},\mathbf{f}^{i}),\mathbf{y}^{i}\big)_{i=1}^{m}$
of graphs $G^{i}$, graph signals $\mathbf{f}^{i}$, and corresponding values $\mathbf{y}^{i}$ that can represent the classes of the graph-signal pairs. The training data is assumed to be drawn i.i.d. from a distribution $\mu_{\mathcal{G}}(\mathbf{x},\mathbf{y})$ that we describe next. [...] More precisely we have
classes $j=1,\ldots,\Gamma$, each represented by a RGM $(W^{j},f^{j})$ on a metric-measure space $(\chi^{j},d^{j},\mu^{j})$. [...] For sampling one graph, first, choose a class with probability $\gamma_{j}$, i.e., for $(\mathbf{x},\mathbf{y})\sim\mu_{\mathcal{G}}$ and $j=1,\ldots,\Gamma$,
$\gamma_{j}=\mathbb{P}(\mathbf{y}=j)$.
Independently of the choice of the class, choose the number of nodes $N\sim\nu$, where $\nu$ is a discrete distribution on
$N\in\mathbb{N}$.
After choosing a class $\mathbf{y}\in\{1,\ldots,\Gamma\}$ and the graph size $N$, a random graph $(G,\mathbf{f})\sim(W^{\mathbf{y}},f^{\mathbf{y}})$ with $N$ nodes is drawn from the space $\chi^{\mathbf{y}}$ with probability density of the nodes $(\mu^{\mathbf{y}})^{N}$.
```

> [!notation]
> - $G_i$, $s_i$ — the $i$-th training graph and its node feature signal; $s^j$ is the signal of the random graph model of class $j$, and the source writes the training signal as `$\mathbf{f}^i$`.
> - $\Gamma$ — the number of classes.
> - $\gamma_j$ — the prior probability of class $j$, $\mathbb{P}(y=j)$.
> - $N$ — the number of nodes of a sampled graph, a random variable.
> - $\nu$ — the discrete distribution of the graph size $N$ on the positive integers.
> - $\omega^j$ — the kernel of the random graph model of class $j$.
> - $\chi^j$ — the set of points of the metric-measure space.
> - $\delta_{\chi^j}$ — the metric on $\chi^j$, written in the source as `$d$`.
> - $\mu^j$ — the probability measure on $\chi^j$.

## Remarks

The source writes the training set as `$\mathcal{T}$` and its size as `$m$`; this note uses $S$ and $n$ for the wiki's training sample and sample size. The assumption restricts both data and target because the class label selects the random graph model from which the graph features are sampled; the per-class regularity conditions are in [[Lipschitz graphons of finite Minkowski dimension]].
