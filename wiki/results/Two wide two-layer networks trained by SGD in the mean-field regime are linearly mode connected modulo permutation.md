---
type: result
summary: Two wide two-layer mean-field networks with a bounded Lipschitz activation, trained independently by one-pass SGD with small steps, can with high probability be permuted so that the loss barrier between them is below any tolerance.
rigor: proved
kind: theorem
provenance: published
source: "[[ferbach2024proving]]"
locator: "Theorem 3.1 and Corollary 3.2"
assumes: ["[[Data distribution with bounded support]]", "[[Bounded Lipschitz activation]]", "[[Independent initial neurons with bounded support]]", "[[Squared loss]]", "[[One-pass SGD]]", "[[Small step sizes along a Lipschitz schedule]]", "[[Mean-field scaling]]", "[[Width above a threshold]]"]
supports: ["[[Most SGD solutions are linearly mode connected modulo permutation]]"]
shows: ["[[Linear mode connectivity modulo permutation]]"]
quantity: ["[[Loss barrier along a linear path]]"]
models: ["[[Two-layer network]]"]
about: ["[[Linear mode connectivity]]"]
review: draft
---

Take a two-layer network in the [[Mean-field scaling|mean-field scaling]], $f(x;\theta) = \frac{1}{m}\sum_{j=1}^{m} a_j\,\varphi(w_j^\top x)$, with a [[Bounded Lipschitz activation|bounded Lipschitz activation]]. Train two copies of it independently by [[One-pass SGD|one-pass stochastic gradient descent]] on the [[Squared loss|squared loss]]. The data come from a [[Data distribution with bounded support|distribution with bounded support]], the two runs start from [[Independent initial neurons with bounded support|independent draws of the same initial distribution of the neurons]], use the same [[Small step sizes along a Lipschitz schedule|schedule of small step sizes]] and run for the same training time. Call their parameters at the end $\theta$ and $\theta'$.

Then for every failure probability $\delta > 0$ and every tolerance $\kappa > 0$ there is a [[Width above a threshold|width]] $m_0$, and for every width $m \ge m_0$ a scale of the step sizes, below which the following holds. With probability at least $1 - \delta$ over the two runs, a permutation of the hidden units of the second network, which gives the parameters $\tilde{\theta}'$ of the same function, satisfies for every $\tau \in [0, 1]$

$$R\bigl(\tau\,\theta + (1-\tau)\,\tilde{\theta}'\bigr) \;\le\; \tau\,R(\theta) + (1-\tau)\,R(\theta') + \kappa ,$$

where $R$ is the risk under the squared loss. So the loss barrier along the straight line between the two trained networks, after the permutation, is at most $\kappa$. Before taking the risk, the output along the line is within $\kappa$ of the interpolation of the two outputs, at almost every input.

> [!notation]
> - $a_j$ — the output weight of hidden unit $j$.
> - $\tilde{\theta}'$ — the parameters of the second trained network after the permutation of its hidden units.
> - $\tau$ — the position along the straight line between the two networks.
> - $\delta$ — the failure probability.
> - $\kappa$ — the tolerance on the excess risk along the line.
> - $m_0$ — the width above which the statement holds.

```quote
Consider two two-layer neural networks as in Equation 3 trained with equation SGD with the same initialization over the weights independently and for the same underlying time $T$. Suppose 1 and 2 to hold. Then $\forall\delta,{\text{err}},\exists N_{min}$ such that if $N\geq N_{min},\exists\varepsilon_{max}(N)$ such that if $\varepsilon\leq\varepsilon_{max}(N)$ in Equation 4, then with probability at least $1-\delta$ over the training process, there exists a permutation of the second network’s hidden layer such that for almost every $x\sim P$:

$$\begin{split}&|t\hat{f}_{N}(x;\theta_{A})+(1-t)\hat{f}_{N}(x;\theta_{B})\\
&-\hat{f}_{N}(x;t\theta_{A}+(1-t)\tilde{\theta}_{B})|\leq{\text{err}}\,,\quad\forall t\in[0,1]\,.\end{split}$$
```

## Proof

The source proves it in its Appendix C, in three steps.

1. In the mean-field regime, with a large width and small steps, the neurons of each network stay close throughout training to independent samples of one distribution. That distribution is the solution of the mean-field equation at that time, and it is the same for both networks, since they start from the same distribution and train for the same time (Lemma C.1, from Mei, Misiakiewicz and Montanari 2019).
2. Two sets of $m$ independent samples of one distribution with bounded support can be matched one to one so that the average distance between matched samples tends to zero as $m$ grows. Optimal transport between two empirical measures of the same size is such a matching, a permutation, and its cost is a Wasserstein distance between empirical measures, which tends to zero.
3. Under that permutation, the output of the network with interpolated parameters differs from the interpolation of the two outputs by at most a constant times the average distance between matched neurons, since the activation is bounded and Lipschitz. The squared loss is convex in the output, so the risk along the line is at most the interpolation of the two risks plus that difference (Corollary 3.2).

## Remarks

- The source writes the width as `N`, the tolerance as `err`, the interpolation parameter as `t`, the data distribution as `P` and the two networks as `θ_A` and `θ_B`; this wiki writes $m$, $\kappa$, $\tau$, $\mathcal{D}$, $\theta$ and $\theta'$.
- The statement covers noiseless stochastic gradient descent without a penalty. With a ridge penalty and added Gaussian noise it holds too, under a further smoothness condition on the correlations of the neurons with the data and with each other (the source's Assumption 2). The source's Assumption 1 also asks that these correlations, as functions of the input weights, be differentiable with bounded and Lipschitz gradients.
- This is the conjecture of [[entezari2022role]] proved in one setting: [[Most SGD solutions are linearly mode connected modulo permutation]]. The setting is far from the networks of the conjecture's experiments. The networks have two layers and an activation that excludes the [[ReLU]]. The width needed is not explicit in the statement and grows fast as the tolerance shrinks. The training is in the mean-field regime, where the neurons of a wide network evolve nearly independently, and the proof rests on that independence. The source names the independence of the neurons of trained deep networks as what a proof for them would need.
- At random initialization, [[entezari2022role]] prove the statement for one-hidden-layer ReLU networks: [[Wide one-hidden-layer ReLU networks are linearly mode connected at initialization modulo permutation]]. They suggest that a more involved proof might extend it to the NTK regime. The source's own result for random networks (its Section 5) needs a width of order a power of the inverse tolerance with exponent the input dimension. Entezari and coauthors need exponent $2d + 4$.
