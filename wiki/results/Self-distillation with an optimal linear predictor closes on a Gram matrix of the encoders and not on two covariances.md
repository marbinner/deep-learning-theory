---
type: result
summary: "The self-distillation flow with an exact linear predictor moves the Gram matrix of the encoders in canonical coordinates by an equation of its own, while the two second moments that fix the predictor need a third one."
rigor: proved
kind: proposition
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
assumes: ["[[Two views with an integrable density ratio]]", "[[Square-integrable encoders with a linear predictor]]", "[[Ridge-regularized symmetric prediction loss]]", "[[Self-distillation flow with an optimal linear predictor]]"]
independent-of: [target, initialization, regime]
uses: ["[[Coordinates of two encoders in the canonical directions of their views]]", "[[Self-distillation with an optimal linear predictor has a Lyapunov function and converges from every start]]"]
about: ["[[Non-contrastive self-supervised learning]]", "[[Closure of training on a small state]]"]
review: draft
---

Let two encoders $U$ and $V$ with values in $\mathbb{R}^m$ follow the [[Self-distillation flow with an optimal linear predictor]] with penalty $\lambda > 0$, on [[Two views with an integrable density ratio|views with an integrable density ratio]]. Use the [[Coordinates of two encoders in the canonical directions of their views|canonical coordinates]] $\Phi$, $\Delta$ and $G = \Phi^\top\Phi$. Besides $C_{\mathrm{in}} = \Phi\Phi^\top$ and $C_{\mathrm{cross}} = \Phi\Delta\Phi^\top$ let

$$C_2 = \Phi \Delta^2 \Phi^\top = \mathbb{E}\bigl[ \bar V \bar V^\top + \bar U \bar U^\top \bigr] , \qquad \bar V = \mathbb{E}[V(x_2) \mid x_1], \quad \bar U = \mathbb{E}[U(x_1) \mid x_2] ,$$

the second moment of what each view says on average about the embedding of the other.

1. **The Gram matrix closes.** From every start, with $M_1 = (G + \lambda I)^{-1}$ and the symmetric matrix $\Psi(G) = I - M_1 \Delta G \Delta M_1$,

   $$\frac{\mathrm{d}G}{\mathrm{d}t} = -\lambda \bigl( \Psi(G)\, G + G\, \Psi(G) \bigr) .$$

   The same holds for steps of any size: if $\Phi_{t+1} = \Phi_t - \eta\lambda\, \Phi_t \Psi(G_t)$, then $G_{t+1} = \bigl(I - \eta\lambda \Psi(G_t)\bigr)\, G_t\, \bigl(I - \eta\lambda \Psi(G_t)\bigr)$.

2. **The two second moments do not close.** With the predictor $P = C_{\mathrm{cross}} (C_{\mathrm{in}} + \lambda I)^{-1}$,

   $$\frac{\mathrm{d}C_{\mathrm{in}}}{\mathrm{d}t} = -2\lambda \bigl( C_{\mathrm{in}} - P^\top P \bigr), \qquad \frac{\mathrm{d}C_{\mathrm{cross}}}{\mathrm{d}t} = -2\lambda C_{\mathrm{cross}} + P^\top \bigl( C_2 - P C_{\mathrm{cross}} \bigr) + \bigl( C_2 - P C_{\mathrm{cross}} \bigr)^\top P .$$

   If $\Delta$ has at least three different diagonal entries, there are two pairs of encoders with the same $C_{\mathrm{in}}$ and the same $C_{\mathrm{cross}}$ for which $C_{\mathrm{cross}}$ has different velocities. Two different canonical correlations are enough for this.

3. **An isotropic exception.** If every column of $\Phi_0$ that is not zero belongs to an entry $c$ or $-c$ of $\Delta$, with one number $c$, then this stays so, $C_2 = c^2 C_{\mathrm{in}}$ at all times, and the pair $(C_{\mathrm{in}}, C_{\mathrm{cross}})$ closes.

> [!notation]
> - $C_2$ — the second moment of the conditional mean of each embedding given the other view, an $m \times m$ matrix.
> - $\bar U$, $\bar V$ — the conditional mean of an embedding given the other view.
> - $M_1$ — the matrix $(G + \lambda I)^{-1}$, with a row and a column for each canonical pair.
> - $\Psi$ — the symmetric matrix that multiplies $\Phi$ in the velocity of the flow, a function of $G$.
> - $c$ — the common absolute value of the entries of $\Delta$ in part 3.

## Proof

**The flow in coordinates.** The first encoder moves with velocity $-P^\top(PU - \bar V) - \lambda U$ and the second with $-P^\top(PV - \bar U) - \lambda V$. The map that sends $(U, V)$ to $(\bar V, \bar U)$ is the one that $\Delta$ diagonalizes, so it sends $\Phi$ to $\Phi\Delta$. Hence

$$\frac{\mathrm{d}\Phi}{\mathrm{d}t} = -P^\top \bigl( P\Phi - \Phi\Delta \bigr) - \lambda\Phi .$$

It also gives $C_2 = (\Phi\Delta)(\Phi\Delta)^\top$, which is the second formula for $C_2$. Write $M_{\mathrm{in}} = (C_{\mathrm{in}} + \lambda I)^{-1}$. From $(\Phi\Phi^\top + \lambda I)\Phi = \Phi(\Phi^\top\Phi + \lambda I)$ we have $M_{\mathrm{in}}\Phi = \Phi M_1$, so $P\Phi = \Phi\Delta\Phi^\top M_{\mathrm{in}} \Phi = \Phi\Delta G M_1$ and

$$P\Phi - \Phi\Delta = \Phi\Delta\bigl( G M_1 - I \bigr) = -\lambda\, \Phi\Delta M_1 .$$

With $P^\top = M_{\mathrm{in}} C_{\mathrm{cross}}$ this leads to $P^\top(P\Phi - \Phi\Delta) = -\lambda M_{\mathrm{in}} \Phi\Delta\Phi^\top\Phi\Delta M_1 = -\lambda\,\Phi M_1 \Delta G \Delta M_1$. So

$$\frac{\mathrm{d}\Phi}{\mathrm{d}t} = -\lambda\, \Phi\, \Psi(G) .$$

This is the form that the source of the flow gives in its Proposition B.2. All products are well defined: $\Phi$ has $m$ rows that are square-summable, $\Delta$ is bounded by $1$ and $M_1$ by $1/\lambda$. The flow exists for all times ([[Self-distillation with an optimal linear predictor has a Lyapunov function and converges from every start]]; its proof of existence does not use that the correlations are distinct).

**Part 1.** $\Psi(G)$ is symmetric and depends on $\Phi$ through $G$ alone. The product rule for $G = \Phi^\top\Phi$ gives the equation, and multiplying out $\Phi_{t+1}^\top\Phi_{t+1}$ gives the one for steps.

**Part 2.** Use the first form of the flow. For $C_{\mathrm{in}} = \Phi\Phi^\top$,

$$\frac{\mathrm{d}\Phi}{\mathrm{d}t}\Phi^\top = -P^\top \bigl( P C_{\mathrm{in}} - C_{\mathrm{cross}} \bigr) - \lambda C_{\mathrm{in}} = \lambda P^\top P - \lambda C_{\mathrm{in}} ,$$

because $C_{\mathrm{cross}} = P (C_{\mathrm{in}} + \lambda I)$. Adding the transpose gives the first equation. In the same way

$$\frac{\mathrm{d}\Phi}{\mathrm{d}t}\Delta\Phi^\top = -P^\top\bigl( P C_{\mathrm{cross}} - C_2 \bigr) - \lambda C_{\mathrm{cross}} ,$$

and adding the transpose gives the second.

For the two encoders, let $\delta_1, \delta_2, \delta_3$ be three different entries of $\Delta$. Let only the first row of $\Phi$ be nonzero, with entries $\sqrt{\alpha_1}, \sqrt{\alpha_2}, \sqrt{\alpha_3}$ in the three matching columns and $\alpha_i > 0$. Then $C_{\mathrm{in}}$, $C_{\mathrm{cross}}$ and $C_2$ have one nonzero entry each, in the first place, with the values

$$\nu = \sum_i \alpha_i , \qquad \kappa = \sum_i \delta_i \alpha_i , \qquad \mu = \sum_i \delta_i^2 \alpha_i ,$$

and the first entry of the velocity of $C_{\mathrm{cross}}$ is

$$-2\lambda\kappa + \frac{2\kappa}{\nu + \lambda} \Bigl( \mu - \frac{\kappa^2}{\nu + \lambda} \Bigr) .$$

Choose the $\alpha_i$ with $\kappa \neq 0$. There is a vector $z \ne 0$ in $\mathbb{R}^3$ with $\sum_i z_i = 0$ and $\sum_i \delta_i z_i = 0$. The three vectors with entries $1$, $\delta_i$ and $\delta_i^2$ are linearly independent, because the $\delta_i$ are different (Vandermonde), so $\sum_i \delta_i^2 z_i \ne 0$. For small $\varepsilon > 0$ the numbers $\alpha_i + \varepsilon z_i$ are positive. They give the same $\nu$ and $\kappa$ and a different $\mu$, and therefore a different velocity. With two different canonical correlations $c_1$ and $c_2$ the diagonal of $\Delta$ has the four different entries $\pm c_1$ and $\pm c_2$.

**Part 3.** Suppose that column $j$ of $\Phi$ is zero. Then row and column $j$ of $G$ are zero, column $j$ of $M_1$ is $1/\lambda$ times the $j$-th unit vector, and column $j$ of $M_1\Delta G\Delta M_1$ is zero. So the velocity of column $j$ is $-\lambda$ times the column, which is zero. By uniqueness of the solution the column stays zero. On the remaining columns $\Delta^2 = c^2 I$, hence $C_2 = c^2 C_{\mathrm{in}}$, and both equations of part 2 are equations in $C_{\mathrm{in}}$ and $C_{\mathrm{cross}}$.

> [!notation]
> - $M_{\mathrm{in}}$ — the matrix $(C_{\mathrm{in}} + \lambda I)^{-1}$.
> - $\delta_i$ — three different diagonal entries of $\Delta$.
> - $\alpha_i$ — the squared coefficients of the first embedding coordinate in three canonical pairs.
> - $\nu$, $\kappa$, $\mu$ — the one nonzero entry of $C_{\mathrm{in}}$, of $C_{\mathrm{cross}}$ and of $C_2$ in the example.
> - $z$ — the change of the $\alpha_i$ that leaves $\nu$ and $\kappa$ as they are.
> - $\varepsilon$ — the size of that change.

## Remarks

- **What this adds.** [[arbel2026peira]] proves convergence with a Lyapunov function that is written in $C_{\mathrm{in}}$ and $C_{\mathrm{cross}}$. One could take this to mean that the two matrices are the state of training. They fix the predictor and the value of the Lyapunov function. They do not fix their own future.
- **How large the closed state is.** $G$ has a row for every canonical pair, so for arbitrary encoders it is infinite. Suppose that the two views are jointly Gaussian with mean zero, in $d_1$ and $d_2$ dimensions, and that the encoders start linear. Conditional means are then linear, so the encoders stay linear, and $G$ is a symmetric matrix with $d_1 + d_2$ rows, whatever $m$ is.
- **It is a hierarchy.** The same computation gives for $\Phi\Delta^j\Phi^\top$ a velocity that contains $\Phi\Delta^{j+1}\Phi^\top$. If $\Delta$ has finitely many different entries, finitely many of these matrices close.
- **The first equation is a balance.** At rest $C_{\mathrm{in}} = P^\top P$. It is the counterpart, for a predictor at its optimum, of [[Weight decay balances the predictor and the online network]].
- **The gradient flow of the [[PEIRA objective]]** behaves alike. There $\mathrm{d}\Phi/\mathrm{d}t = -\lambda\,\Phi\,(I - M_1\Delta M_1)$, so $G$ closes, and the velocity of $C_{\mathrm{cross}}$ contains $M_{\mathrm{in}}(C_2 - P C_{\mathrm{cross}})$.
- **What it does not cover.** The predictor is exact and the expectations are those of the population. With second moments estimated on mini-batches, or with moving averages of them, the state has to contain more, and nothing is claimed here. For steps of finite size only the closure is shown, and not that the Lyapunov function decreases or that the iteration converges.
- We compared the velocity of $\Phi$ and both formulas of part 2 with the defining equations in floating point, for random encoders with $m = 3$ and ten canonical pairs. They agree to rounding.
