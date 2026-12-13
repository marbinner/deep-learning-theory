---
type: result
summary: In a two-well scalar model, stochastic AdamW with a small fixed step size enters the lower-loss well almost surely and never settles, and the mean accumulated time to cross grows exponentially in the inverse step size.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2026residence]]"
locator: "Section 4.3, Example 2 and Corollary 4"
assumes: ["[[AdamW]]", "[[The AdamW state field]]", "[[AdamW is run with a fixed small step size and an independent draw at every step]]", "[[The objective is smooth near its critical points and its critical values are isolated]]", "[[Stochastic AdamW starts from a fixed position with zero moment estimates]]", "[[AdamW takes constant steps and the step bound falls to zero]]"]
uses: ["[[The accumulated hitting time of the lower-loss well]]"]
independent-of: [data, target, architecture]
quantity: "[[The accumulated hitting time of the lower-loss well]]"
about: "[[Convergence of Adam]]"
review: draft
---

On the two-well objective written by the source as `F`, the integral from $0$ to $x$ of the product $\tanh(u)\tanh(u-1)\tanh(u-3)$, with a local minimum at the start $x_0 = 0$, a barrier at $x = 1$ and a deeper minimum at $x = 3$, run by [[AdamW]] with a two-point sampled gradient, constant steps and a fixed sufficiently small positive weight decay: for every sufficiently small step size the run enters the lower-loss region $\{x > 2\}$ with probability one, the position converges to no finite limit at every step size between zero and one, and the [[The accumulated hitting time of the lower-loss well|mean accumulated time]] to that entry lies between $\mathrm{e}^{c_1/\eta}$ and $C\,\mathrm{e}^{c_2/\eta}$ for constants $c_1 < c_2$ and $C$ depending on the model and the decay.

```quote
#### Example 2 (Eventual entry into a lower-loss region) .

For $x\in\mathbb{R}$, take

$$F(x)=\int_{0}^{x}\tanh(s)\tanh(s-1)\tanh(s-3)\,ds.$$

Use a two-point sampled gradient with
$\mathbb{P}(g(x,\xi)=\pm 2)=(2\pm F^{\prime}(x))/4$, so that
$\mathbb{E}g(x,\xi)=F^{\prime}(x)$. With $a=b=\varepsilon=1$, $x_{0}=0$, zero uncorrected moments,
$h_{n}=\eta$, and $\alpha_{n}=\beta_{n}=1-\eta$, Assumptions 1′,
2, and 4(i)–(v) hold. For fixed sufficiently small positive
$\lambda$, the selected equilibrium is $e_{\lambda}=(0,0,4)$ and is
locally exponentially stable.

Eventual entry into the lower-loss region.
For each fixed sufficiently small $\lambda>0$ and every sufficiently
small $\eta>0$, define the first hitting index by

$$\tau_{\rm hit}:=\inf\{n\geq 1:x_{n}>2\}\qquad\text{and}\qquad\mathbb{P}(\tau_{\rm hit}<\infty)=1.$$

(19)

At this first crossing, $2<x_{\tau_{\rm hit}}<3$ and hence
$F(x_{\tau_{\rm hit}})<0=F(0)$.

Moreover, for every fixed $0<\eta<1$,

$$\mathbb{P}\,\Bigl(x_{n}\text{ converges to a finite limit}\Bigr)=0.$$

(20)

[...]

#### Corollary 4 (Exponential order of the mean hitting time) .

In the two-point model of Example 2, fix
sufficiently small $\lambda>0$ and set
$T_{\rm hit}^{\eta}=\eta\tau_{\rm hit}$, with
$\tau_{\rm hit}$ as in (19).
There are $0<c_{1}<c_{2}$, $C,\eta_{0}>0$, depending on the fixed model
and $\lambda$, such that for $0<\eta\leq\eta_{0}$,

$$e^{c_{1}/\eta}\leq\mathbb{E}T_{\rm hit}^{\eta}\leq Ce^{c_{2}/\eta}.$$

(21)
```

> [!notation]
> - $F$ — the two-well objective of the model, a function of the position on $\mathbb{R}$ with `F(0) = 0`, `F(1) ≈ 0.137` and `F(3) ≈ -0.574`: the source writes it for the loss whose wells the run crosses.
> - $u$ — the variable of integration in the objective: the position variable the integral runs over, a dummy variable bound by the integral.
> - $g(x, \xi)$ — the two-point sampled gradient of the model: it takes the values $\pm 2$ with probabilities $(2 \pm F'(x))/4$, where $F$ is the two-well objective above; its expectation over $\xi$ is the derivative of the objective at $x$.
> - $\tau_{\mathrm{hit}}$ — the first hitting index: the first step at which the position exceeds $2$, beyond which the loss is below its value at the start.
> - $c_1$, $c_2$, $C$ — positive constants depending on the fixed model and the decay: the two exponents of the mean hitting time and its upper prefactor.

## Remarks

- The two conclusions coexist: at each fixed sufficiently small step size the escape is almost sure, yet the mean time to it is exponential in $1/\eta$, so for any horizon polynomial in $1/\eta$ the run resides near the initial well with probability tending to one as $\eta \downarrow 0$ — the residence bounds of the same paper cover exactly these growing horizons. The source states this coexistence at the end of Section 4.3.
- Almost-sure nonconvergence holds at every step size between zero and one, not only small ones: both gradient signs recur forever, and a finite position limit would force the first moment, then the gradient, to converge.
- The mechanism is a long block of negative-gradient draws carrying the position over the barrier; the mean time is exponential because such a block has exponentially small probability. The result needs the weight decay positive and bounded by a threshold depending on the model; the paper states no escape result at zero decay.
- The model is scalar with a two-point oracle, built to meet the paper's global assumptions exactly; Appendix F.2 of the source gives a smooth bounded-gradient oracle in the same model, and the experiments of Section 4.5 illustrate the fluctuation and bias mechanisms on regression and language-model adaptation without proving them.
- The escape here is over a barrier of the objective, not over a saddle of the loss landscape in high dimension: the Hessian-kernel condition of [[The objective is smooth near its critical points and its critical values are isolated]] holds trivially on a line, and the result says nothing about which critical point a trained network reaches.