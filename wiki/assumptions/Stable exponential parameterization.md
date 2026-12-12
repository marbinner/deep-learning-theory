---
type: assumption
axis: initialization
summary: The diagonal recurrent matrix of a linear recurrent network is parameterized so that every eigenvalue stays in the closed unit disk during training, by an exponential of a negative parameter.
source: "[[orvieto2023resurrecting]]"
locator: "Section 3.3, Enforcing stability"
review: draft
---

The eigenvalues of the diagonal recurrent matrix of a [[Linear recurrent network (definition)|linear recurrent network]] are parameterized as

$$\zeta_j = \exp\bigl(-\exp(\nu_j^{\log}) + \mathrm{i}\vartheta_j\bigr),$$

where $\nu_j^{\log} \in \mathbb{R}$ and $\vartheta_j \in \mathbb{R}$ are the parameters that training updates, and $\nu_j^{\log}$ is initialized at $\log(\nu_j)$ for the $\nu_j$ of the initialization distribution. The inner exponential keeps the magnitude $|\zeta_j| = \exp(-\exp(\nu_j^{\log}))$ at most $1$ for every value of the parameter: at initialization it is at most one because $\nu_j > 0$, and the positive nonlinearity preserves that for all later values.

> [!notation]
> - $\zeta_j$ — the $j$-th eigenvalue of a diagonal recurrent matrix; the source writes it $\lambda$ and gathers them in `Λ`.
> - $\nu_j$ — the log-magnitude of the $j$-th eigenvalue before the phase is added; the source writes it `\nu`.
> - $\vartheta_j$ — the phase of the $j$-th eigenvalue, uniform on $[0, 2\pi)$; the source writes it `\theta`, a symbol this wiki reserves for trainable parameters.

```quote
To see this, note that at initialization, $|\lambda_{j}|=|\exp(-\nu_{j})|\leq 1$ since $\nu_{j}>0$. Therefore, to preserve stability during training, we can use an exponential or another positive nonlinearity: $\lambda_{j}:=\exp(-\exp(\nu_{j}^{\log})+i\theta_{j})$, where $\nu^{\log}\in\mathbb{R}^{N}$ is the parameter we optimize, and we set $\nu_{j}^{\log}:=\log(\nu)$ at initialization. [...] We choose an exponential non-linearity over a simple ReLU nonlinearity to increase granularity around $|\lambda|=1$, achieved at $\nu^{\log}=-\infty$ (while $|\lambda|=0$ is achieved at $\nu^{\log}=\infty$).
```

## Remarks

- The source calls this the stable exponential parameterization and contrasts it with learning the real and imaginary parts of the diagonal matrix directly (Section 3.3). Its ablation (Table 2) reports that the exponential form takes Pathfinder above random chance where the real-plus-imaginary form does not, and that enforcing stability lifts Pathfinder from $65.4\%$ to $93.5\%$.
- The parameterization decouples the magnitude and the phase of the eigenvalue: the real part of $\zeta_j^k$ is $\exp(-k\nu_j)\cos(k\vartheta_j)$, a function of the two parameters separately, which the source connects to easier optimization with Adam, a diagonal preconditioner (Section E.2, Figure 8).
- The condition restricts the parameterization, not the value at initialization: with $\nu_j^{\log}$ free, the magnitude can approach $1$ (at $\nu_j^{\log} \to -\infty$) but never exceed it. The initialization on the [[Uniform eigenvalues on a ring|ring]] is a separate choice.
- The same idea appears in the state-space models as the positive nonlinearity on the real part of the continuous-time eigenvalues before discretization; the source notes that in models inspired by S4 the real part of $A$ is often fed into a positive nonlinearity, as it does itself, and claims that the power of the exponential parameterization lies in the magnitude-phase decoupling rather than in accurate integration (Section 4, "Matrix exponentials make training easier").
- The source reports that learning the diagonal model in real plus imaginary parts was observed to be less stable than the dense model in some experiments (Section 3.3), which is what motivates the condition.