---
type: result
summary: For mean-aggregation MPNNs on graphs from class-conditional random graph models, the expected squared generalization gap is at most a term of order 1/n plus a complexity term that decays with graph size.
rigor: proved
kind: theorem
provenance: published
source: "[[maskey2022generalization]]"
locator: "Theorem 3.3 (Section 3.2)"
assumes: ["[[Graphs of each class are sampled from a random graph model]]", "[[Lipschitz graphons of finite Minkowski dimension]]", "[[Mean-aggregation MPNN with Lipschitz message and update functions]]", "[[Lipschitz bounded loss on graph labels]]"]
independent-of: [initialization, algorithm, regime]
quantity: ["[[Generalization gap (definition)]]"]
architectures: ["[[Graph neural networks]]"]
review: draft
---

Let $S$ be a training set of $n$ labeled graphs drawn independently from the class-conditional [[Random graph model|random graph models]] of the assumptions, with $\Gamma$ classes and class priors $\gamma_j$, and let the graph size $N$ be drawn from $\nu$. Let $M_\theta$ be a mean-aggregation message-passing network in the class $\operatorname{Lip}_{\Lambda,C_{\mathrm{bias}}}$ with global mean pooling, let $M_\theta^{\mathrm{pool}}$ denote its pooled graph predictor, and let $\hat R(M_\theta^{\mathrm{pool}})$ and $R(M_\theta^{\mathrm{pool}})$ be the empirical and expected risks under the Lipschitz bounded loss $\ell$. Then there exists a constant $C>0$ such that

$$\mathbb{E}_{S}\left[\sup_{M_\theta\in\operatorname{Lip}_{\Lambda,C_{\mathrm{bias}}}}\Big(\hat R(M_\theta^{\mathrm{pool}})-R(M_\theta^{\mathrm{pool}})\Big)^2\right]\le\frac{2^\Gamma 8\lVert\ell\rVert_\infty^2\pi}{n}+\frac{2^\Gamma \alpha_\ell^2 C}{n}\sum_{j=1}^\Gamma\gamma_j\big(1+\lVert s^j\rVert_\infty^2+\beta_{s^j}^2\big)\mathbb{E}_{N\sim\nu}\left[\frac{1}{N}+\frac{1+\log N}{N^{1/(D_{\chi^j}+1)}}+O\Big(\exp(-N)N^{3L-\frac{3}{2}}\Big)\right],$$

where the loss $\ell$ is evaluated on the pooled graph predictor and $L$ is the network depth.

```quote
We consider a graph classification task with a training set $\mathcal{T}=(\mathbf{x}^{i}=(G^{i},\mathbf{f}^{i}),\mathbf{y}^{i})_{i=1}^{m}$ and $\Gamma$ classes. The graphs and graph features in $\mathcal{T}$ are drawn i.i.d. from a probability distribution $\mu_{\mathcal{G}}(\mathbf{x},\mathbf{y})$ as described in Subsection 2.4. We recall that the distribution that samples the size of the graph is denote by $\nu$.

Given a MPNN with pooling, $\Theta^{P}$, and its output dimension $\mathbb{R}^{F_{T}}$, we consider a non-negative loss function
$\mathcal{L}:\mathbb{R}^{F_{T}}\times\{1,\ldots,\Gamma\}\to[0,\infty)$.
Additionally, we assume that $\mathcal{L}$ is Lipschitz continuous with Lipschitz constant $L_{\mathcal{L}}$. Note that although the cross-entropy loss, a popular choice for loss function in classification tasks, is not Lipschitz-continuous, cross-entropy composed on softmax is.

#### Theorem 3.3 .

There exists a constant $C>0$ such that

$\displaystyle\mathbb{E}_{\mathcal{T}\sim p^{m}}\left[\sup_{\Theta\in\mathrm{Lip}_{L,B}}\Big(R_{emp}(\Theta^{P})-R_{exp}(\Theta^{P})\Big)^{2}\right]\leq\frac{2^{\Gamma}8\|\mathcal{L}\|_{\infty}^{2}\pi}{m}$

$\displaystyle+\frac{2^{\Gamma}L_{\mathcal{L}}^{2}C}{m}\sum_{j}\gamma_{j}\big(1+\|f^{j}\|^{2}_{\infty}+L_{f^{j}}^{2}\big)\cdot\left(\mathbb{E}_{N\sim\nu}\left[\frac{1}{N}+\frac{1+\log(N)}{N^{1/(D_{\chi^{j}}+1)}}+\mathcal{O}\left(\exp(-N)N^{3T-\frac{3}{2}}\right)\right]\right),$

where $C$ is specified in Subsection C.2 of the appendix.
```

> [!notation]
> - $\Gamma$ — the number of classes.
> - $\gamma_j$ — the prior probability of class $j$.
> - $\nu$ — the distribution of graph size $N$.
> - $N$ — the number of nodes of a graph.
> - $M_\theta$ — a mean-aggregation message-passing network with parameters $\theta$; $M_\theta^{\mathrm{pool}}$ is its pooled graph predictor. The source writes the network as `$\Theta$`, which this wiki reserves for the neural tangent kernel.
> - $\operatorname{Lip}_{\Lambda,C_{\mathrm{bias}}}$ — the class of mean-aggregation networks with Lipschitz bound $\Lambda$ and origin bound $C_{\mathrm{bias}}$; the source writes it `$\mathrm{Lip}_{L,B}$`.
> - $s^j$ — the graph signal of class $j$, and $\beta_{s^j}$ its Lipschitz constant; the source writes them `$f^j$` and `$L_{f^j}$`.
> - $C$ — a constant bounded in the source's Section C.2, depending on the class of networks and random graph models.

## Proof

The source proves the theorem in its Section C.2 of the appendix. It first uses the uniform convergence of a graph MPNN to the corresponding continuous MPNN on the graphon (the source's Theorem 3.1) to replace the graph empirical risk by its continuous counterpart uniformly over the network class, and then bounds the estimation error of the continuous MPNN via covering numbers of the metric spaces and the Lipschitz constants of the kernels, signals, message and update functions. The resulting bound splits into the two terms displayed: the first, of order $1/n$, is independent of the model complexity, and the second is the complexity constant $C$ times the expectation over graph size of a term of order $1/N$ plus a convergence term decaying like $\log(N)/N^{1/(D_{\chi^j}+1)}$.

## Remarks

The source writes the sample size as `m`, the depth as `T`, and the network class as `$\mathrm{Lip}_{L,B}$`; this note uses $n$, $L$, and $\operatorname{Lip}_{\Lambda,C_{\mathrm{bias}}}$. The constant $C$ depends on the origin bound $C_{\mathrm{bias}}$, the depth $L$, the Lipschitz bound $\Lambda$, and the regularity constants of the random graph models; the source's Remark 3.4 bounds $\sqrt C$ by a factor that contains the origin bound and the Lipschitz bound raised to a power linear in the source's depth (the source writes the depth as `T` and the Lipschitz bound as `L`), so $C$ grows exponentially with the depth $L$ and polynomially with the Lipschitz bound $\Lambda$ (with degree depending on the depth). The bound carries a separate explicit factor $2^\Gamma$ that is exponential in the number of classes $\Gamma$; the source notes that the dependence on the depth and Lipschitz bound can be alleviated by regularizing the Lipschitz bound, and that the exponential dependence on the number of classes can be eliminated under representative class counts. The bound is a non-asymptotic bound on the expected squared generalization gap for the mean-aggregation MPNN class on graphs sampled from the class-conditional random graph models.
