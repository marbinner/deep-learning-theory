---
type: result
summary: With the exact optimal transport plan inside each minibatch, the joint objective at its optimum and the straightness of the flow go to zero as the batch grows, and the transport cost goes to the squared Wasserstein distance.
rigor: proved
kind: theorem
provenance: published
source: "[[pooladian2023multisample]]"
locator: "Theorem 4.2"
about: ["[[Flow matching]]", "[[Choice of coupling in flow matching]]"]
assumes: ["[[Bounded supports and a continuous optimal transport map]]", "[[The empirical plan converges to the population plan]]"]
independent-of: [target, initialization, algorithm, regime]
models: []
architectures: []
review: draft
---

Let $q_0$ and $q_1$ be the source and the target distribution on $\mathbb{R}^d$, and let a batch of $N$ samples of each be coupled by the exact optimal transport plan between them, the coupling that solves the optimal transport problem within the batch exactly. Suppose the supports of $q_0$ and $q_1$ are bounded, as in [[Bounded supports and a continuous optimal transport map]], and the plan of the batch converges weakly to the plan of the population, as in [[The empirical plan converges to the population plan]]. Then, as the batch size grows:

1. the value at the optimum of the joint flow matching objective, the mean squared difference between the endpoint direction and the marginal vector field along the interpolation, goes to zero — this conclusion needs the bounded supports, the weak convergence, and the optimal transport map between the two distributions continuous as well, as in [[Bounded supports and a continuous optimal transport map]];
2. the straightness of the flow of the marginal vector field goes to zero — under the two assumptions of bounded supports and weak convergence alone;
3. the transport cost of that flow, the mean squared displacement of the flow's endpoint map, is at least the squared Wasserstein distance between $q_0$ and $q_1$ at every batch size — the cost of a map, by Equation 46 of the source — and goes to it as the batch grows — under the two assumptions of bounded supports and weak convergence alone.

```quote
Suppose that Multisample Flow Matching is run with BatchOT. Then, as $k\to\infty$, [...] The value of the Joint CFM objective (Equation (15)) for the optimal $u_{t}$ converges to 0. [...] The straightness $S$ for the optimal marginal vector field $u_{t}$ (Equation (18)) converges to zero. [...] The transport cost $\mathbb{E}_{q_{0}(x_{0})}\|\psi_{1}(x_{0})-x_{0}\|^{2}$ (Equation (20)) associated to $u_{t}$ converges to the optimal transport cost $W_{2}^{2}(p_{0},p_{1})$.
```

> [!notation]
> - $q_0$, $q_1$ — the source and the target distribution of the transport problem, the two marginals the coupling has to have.
> - $N$ — the number of samples of each distribution in one minibatch: the size of the batch the coupling is computed on. The source writes it with the letter $k$, the same letter it uses as the index of the samples of the batch and of the batch plan, and takes the limit as that letter tends to infinity; this note renames it $N$, so that the letter $k$ keeps its wiki meaning of an index.
> - $u_t$ — the marginal vector field: the mean of the conditional vector field over the coupling, weighted by the density of the path.

## Proof

The source proves it in Appendix D.4 in two parts, as its proof structure says. The first is Theorem D.2, under all three assumptions: the plan of the population does not cross, so its interpolation map is invertible and its marginal field is the endpoint direction itself (Equation 35); the function that averages the squared residual over $t$ is bounded and continuous by Lemma D.3, which needs the bounded supports and the continuity of the optimal transport map; the weak convergence of the batch plan then gives the convergence almost surely, a crude bound with a small number and a probability closes it in expectation, and the variational characterization of the marginal field of the batch passes the limit to it (Equations 36-44). The second is Theorem D.4, under the bounded supports and the weak convergence alone: the straightness tends to zero and the transport cost tends to the Wasserstein distance, by comparing the plan of the batch with the plan of the population through the optimal plan between the two (Lemma D.5), and applying Jensen, Cauchy-Schwarz and the triangle inequality (Equations 48-50); the cost is at least the Wasserstein distance at every batch size because it is the cost of a map (Equation 46). The assumption that the batch plan converges weakly to the population plan is proved for this coupling in Proposition D.1 of the source, from its Theorem D.6 — Theorem 3.2 of Cuesta-Albertos, Matran and Tuero-Diaz — on convergence in distribution of optimal couplings between weakly converging measures.

## Remarks

- The limit is in the batch size, at a fixed pair of distributions with the plan of the population available to the solver in the limit. It is not a rate in the number of samples of the dataset, and it says nothing about the error of a network fitted to the objective from a finite sample.
- The three conclusions are about the optimal vector field of the objective, not about a trained one. The source reads the first as a reduction of the gradient variance both during training and at convergence, through the bound of its Lemma 3.2, which bounds a quantity the source itself calls not the gradient variance but a good proxy for it, and the second as an easier flow to simulate; whether either reading is a statement about a fitted model is this wiki's question, not the source's.
- The source states the theorem informally in the main text and proves the two halves separately in the appendix: the first conclusion needs all three assumptions, the second and third only the bounded supports and the weak convergence, and the weak convergence is proved only for the batch optimal transport coupling itself (Proposition D.1).