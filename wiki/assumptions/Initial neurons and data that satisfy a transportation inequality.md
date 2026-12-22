---
type: assumption
summary: The law of the initial neurons and the law of the data each satisfy a transportation inequality of order one or two, which a law of bounded support does for order one, and the labels are bounded.
axis: [data, initialization]
source: "[[guillin2026uniform]]"
locator: "Sections 2.1 and 2.2, Assumptions (A2) and (A4p)"
review: draft
---

The neurons of a two-layer network start as independent draws from a law $\rho_0$ on $\mathbb{R}^D$. For an order $q$ that is one or two, there is a constant $C_q$ such that $\rho_0$ satisfies the **transportation inequality** of order $q$: for every law $\nu$ on $\mathbb{R}^D$,

$$W_q(\nu,\rho_0)\leq\sqrt{2\,C_q\,\operatorname{KL}(\nu\,\Vert\,\rho_0)} ,$$

where $W_q$ is the Wasserstein distance of order $q$. The data distribution $\mathcal{D}$ satisfies the same inequality on the space of the examples $(x,y)$, with a constant of its own. The labels are bounded by a constant $A$.

> [!notation]
> - $\rho_0$ — the distribution from which the neurons are drawn at initialization.
> - $D$ — the dimension of the parameter of one neuron.
> - $q$ — the order of the transportation inequality, one or two.
> - $C_q$ — the constant of the transportation inequality of order $q$.
> - $\nu$ — any probability law on the space of the parameters of one neuron.
> - $A$ — the bound on the size of a label.

```quote
All of our statements below hold for either choice of $p\in\{1,2\}$. To propagate a $T_{p}$ inequality along the SGD Markov chain, it is natural to assume a $T_{p}$ inequality at initialization and for the data distribution
```

## Remarks

- For order one the inequality says that every Lipschitz function of a draw has sub-Gaussian tails, with one constant for all functions. Every law of bounded support satisfies it (Section 2.2 of the source). Order two is stronger.
- The source writes the order as `p`, the law of the initial neurons as `μ_0` and the data distribution as `π`.
