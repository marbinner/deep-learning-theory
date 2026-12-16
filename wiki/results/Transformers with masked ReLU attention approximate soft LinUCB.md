---
type: result
summary: In a bounded stochastic linear bandit, a decoder-based transformer with masked ReLU attention can match the log-probabilities of soft LinUCB on every action and step to within any small tolerance.
rigor: proved
kind: theorem
provenance: published
source: "[[lin2023transformers]]"
locator: "Section 4.1, Theorem 8"
assumes: ["[[Stochastic linear bandit]]", "[[Bounded linear-bandit action vectors, parameter and noise]]", "[[Causal attention mask]]"]
independent-of: [initialization, objective, algorithm, regime]
uses: ["[[Soft LinUCB]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In a [[Stochastic linear bandit]] whose action vectors, true parameter and noise satisfy the bounds of [[Bounded linear-bandit action vectors, parameter and noise]], and with a decoder-based transformer of masked ReLU attention ([[Causal attention mask]]) using the embedding and extraction maps of the source, the following holds. For any small tolerance $\varepsilon>0$ and temperature $\tau>0$, there is a transformer $\mathrm{TF}^\mathsf{R}_{\theta}$ with clip bound $\log\mathsf{R}=\tilde O(1)$ and dimensions satisfying

$$e\le O(dA),\qquad L=\tilde O(\sqrt{T}),\qquad M\le 4A,\qquad e_{\mathrm{hid}}=\tilde O\!\left(d+A\sqrt{\frac{Td}{\tau\varepsilon}}\right),$$

and weight norm $\lVert\theta\rVert=\tilde O(A+T\sqrt{d}/(\tau\varepsilon^{1/4}))$, such that the algorithm $\mathsf{Alg}_{\theta}$ induced by the transformer satisfies

$$\left|\log\mathsf{Alg}_{\mathrm{sLinUCB}(\tau)}(a_{t,k}\mid D_{t-1},s_t)-\log\mathsf{Alg}_{\theta}(a_{t,k}\mid D_{t-1},s_t)\right|\le\varepsilon$$

for all $t\in[T]$ and $k\in[A]$, where $\mathsf{Alg}_{\mathrm{sLinUCB}(\tau)}$ is [[Soft LinUCB]] and $D_{t-1}$ is the trajectory of states, actions and rewards before step $t$.

```quote
#### Theorem 8 (Approximating the soft LinUCB) .

Consider the embedding mapping ${\tt h}$, extraction mapping ${\tt A}$, and concatenation operator ${\tt cat}$ as in E.1. For any small $\varepsilon,{\tau}>0$, there exists a transformer ${\rm TF}_{\bm{\theta}}^{{\mathsf{R}}}(\cdot)$ with $\log{\mathsf{R}}={\tilde{\mathcal{O}}}(1)$,

$\displaystyle D\leq{\mathrm{O}}(d{A}),~{L}=\tilde{\mathcal{O}}(\sqrt{{T}}),~M\leq 4{A},~D^{\prime}={\tilde{\mathcal{O}}}(d+A\sqrt{Td/({\tau}\varepsilon)}),~{\left|\!\left|\!\left|{{{\bm{\theta}}}}\right|\!\right|\!\right|}={\tilde{\mathcal{O}}}({A}+{T}\sqrt{d}/({\tau}\varepsilon^{1/4})),$

(8)

such that taking ${\mathsf{Alg}}_{{{\bm{\theta}}}}$ as defined in Eq. (2), we have

$$\Big|\log{\mathsf{Alg}}_{{\mathrm{sLinUCB}}(\tau)}({\mathbf{a}}_{t,k}|{D}_{t-1},{s}_{t})-\log{\mathsf{Alg}}_{{{\bm{\theta}}}}({\mathbf{a}}_{t,k}|{D}_{t-1},{s}_{t})\Big|\leq\varepsilon,~~~~\forall t\in[{T}],k\in[{A}].$$

Here ${\mathrm{O}}(\cdot)$ hides some absolute constant, and $\tilde{\mathcal{O}}(\cdot)$ additionally hides polynomial terms in $(\sigma,b_{a}^{-1},B_{a},B_{w},\lambda^{\pm 1})$, and poly-logarithmic terms in $({T},{A},d,1/\varepsilon,1/{\tau})$.
```

> [!notation]
> - $\varepsilon$ — the tolerance on the log-probability: the largest absolute difference allowed between the log-probabilities of the two algorithms.
> - $\tau$ — the softmax temperature of soft LinUCB.
> - $e$, $e_{\mathrm{hid}}$ — the embedding dimension and the hidden dimension of the MLP layers of the transformer; the source writes them `D` and `D^{\prime}`.
> - $M$ — the number of attention heads.
> - $T$ — the number of steps of the bandit; $A$ is the number of actions at a step.
> - $\mathsf{R}$ — the clipping bound of the transformer, in the source written `\mathsf{R}`.
> - $\mathrm{TF}^\mathsf{R}_{\theta}$ — the transformer with parameters $\theta$ and clip bound $\mathsf{R}$; the source writes it `{\rm TF}_{\bm{\theta}}^{{\mathsf{R}}}`.
> - $\mathsf{Alg}$ — an algorithm in the class; $\mathsf{Alg}_\theta$ is the distribution over actions induced by the transformer after its final layer, as defined in the source's Eq. (2).
> - $D_{t-1}$ — the partial trajectory of states, actions and rewards before step $t$, in the source written `D_{t-1}`.
> - $a_{t,k}$ — the $k$-th action vector at step $t$; the source writes it `\mathbf{a}_{t,k}`.
> - $s_t$ — the state at step $t$, which is the action set $\mathbb{A}_t$.

## Proof

The source proves the theorem in its Appendix E.4. It constructs the transformer in layers corresponding to an accelerated-gradient-descent computation of the ridge-regression estimate $w_{\mathrm{ridge},\lambda}^t$, then a computation of the confidence bounds $v_{tk}^\star$ and a softmax; it bounds the approximation error of the matrix inverses and the remaining terms to obtain the log-probability error $\varepsilon$ with the stated width, depth, heads and weight norm. A key component is a construction by which a transformer computes accelerated gradient descent for ridge regression (the source's Lemma 21).

## Remarks

- The theorem is an existence result: it gives parameters of a transformer that approximate soft LinUCB, not an optimization procedure that finds those parameters. The source's Theorem 9 combines the approximation with the supervised-pretraining bound to obtain a regret bound for the learned transformer when both context and expert algorithms are soft LinUCB.
- The construction uses masked ReLU attention rather than softmax attention, which the source says is for technical convenience and expects softmax attention to perform similarly.
- The source gives analogous constructions for Thompson sampling for linear bandits (its Theorem 10, under Gaussian prior and noise assumptions) and for soft UCB-VI in tabular Markov decision processes (its Theorem 12), with corresponding regret bounds (Theorems 11 and 13).
- The approximation theorem itself does not depend on the initialization, objective or algorithm used to find the transformer parameters, or on an asymptotic regime; those are listed under `independent-of`.
