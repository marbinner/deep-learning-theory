---
type: assumption
summary: The neurons of every layer are sampled nearly independently, so that the empirical average of a bounded function of a neuron's draw is close to its expectation up to a fixed error.
axis: algorithm
source: "[[nguyen2023rigorous]]"
locator: "Assumption 4 and Definition 13"
review: draft
---

The neurons of a layer are drawn nearly independently: for every bounded function of the draw of one neuron, the conditional expectation of the function given the draws of the neurons before it differs from its unconditional expectation by at most a number that the condition fixes. The source's Theorem 15 assumes this for the neurons of every layer but the output one, with the error of the draws of layer $l$ at most $m_{l-1}^{-0.501}$.

```quote
Definition 13 ($\eta$-independence) . We say that $(X_{1},\dots,X_{n})\in\Omega_{0}^{n}$ are $\eta$-independent if for all $1$-bounded functions $f$ that maps from $\Omega_{0}$ to a separable Hilbert space, for any $i\in\left[n\right]$, almost surely,

$$\left|\mathbb{E}\left[f(X_{i})\middle|\left\{X_{i^{\prime}},\;i^{\prime}<i\right\}\right]-\mathbb{E}\left[f(X_{i})\right]\right|\leq\eta.$$

#### Assumption 4 ($\bar{\eta}$-independence for neuronal embedding) . [...] For the neuronal embedding in Definition 12 (or Definition 11), for each index $\mathbf{n}$ in the family $\mathsf{Init}$, the sampling rule $\overline{P}_{{\bf n}}$ satisfies that $\left(C_{i}\left(j_{i}\right)\right)_{j_{i}\in\left[n_{i}\right]}\sim\overline{P}_{n_{i}}$ are $\eta_{i-1}$-independent for all $i\in\left[L-1\right]$. In this case, we say the neuronal embedding satisfies $\bar{\eta}$-independence.
```

## Remarks

- This condition restricts how the neurons of a layer are sampled, not the network: it is a weak-independence condition on the sampling rule of the source's neuronal embedding. The source says (after Assumption 4) that it is trivially satisfied when the draws are independent, and that any `n` independent random variables are `n^{-c}`-independent for every `c`.
- The source writes the draws as `X_1, ..., X_n`, the functions as mapping from `\Omega_0` and the error as `\eta`; this note states the condition in words. The source writes the per-layer error as `n_i^{-0.501}` and the tuple of them as `bar{eta}` with `eta_i = n_i^{-0.501}`; the sentence of the statement that names Assumption 4 names the exponent.
