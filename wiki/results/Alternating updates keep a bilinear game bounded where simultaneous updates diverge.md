---
type: result
summary: On the unconstrained bilinear game, simultaneous gradient updates diverge geometrically, while alternating updates stay bounded and their uniform average converges to the equilibrium.
rigor: proved
kind: proposition
provenance: published
source: "[[gidel2019variational]]"
locator: "Proposition 1, Eqs. (11)-(13), proved in Appendix B.1"
assumes: ["[[Two-player zero-sum game]]", "[[Simultaneous gradient descent]]", "[[Alternating gradient descent-ascent]]", "[[The alternating bilinear update has step size below two]]", "[[The initial point is not the equilibrium]]"]
independent-of: [data, target, architecture, regime]
about: ["[[Noise in alternating gradient updates]]", "[[Min-max optimization]]"]
review: draft
---

On the unconstrained bilinear [[Two-player zero-sum game]] $\min_u\max_v uv$ over $u,v\in\mathbb{R}$, with learning rate $\eta$ and a start satisfying [[The initial point is not the equilibrium]], compare the two discrete updates of the source. Write $u_t,v_t$ for the two players' strategies at step $t$; the source uses different letters.

- Under [[Simultaneous gradient descent]], $u_{t+1}^2+v_{t+1}^2=(1+\eta^2)(u_t^2+v_t^2)$, so the iterates diverge geometrically from zero.
- Under [[Alternating gradient descent-ascent]] with a [[The alternating bilinear update has step size below two|step size below two]], the squared norm stays of the same order as its initial value, $u_t^2+v_t^2\asymp u_0^2+v_0^2$, so the iterates are bounded but do not converge to zero.
- The uniform average $(\bar u_t,\bar v_t)=\frac{1}{t}\sum_{s=0}^{t-1}(u_s,v_s)$ of the simultaneous iterates diverges geometrically, while that of the alternating iterates converges to zero with squared norm of order $(u_0^2+v_0^2)/(\eta^2 t^2)$.

```quote
The simultaneous iterates diverge geometrically and the alternating iterates defined in (11) are bounded but do not converge to 0 as

$$\emph{Simultaneous\mathrel{\mathop{\ordinarycolon}}}\;\;\theta_{t+1}^{2}+\phi_{t+1}^{2}=(1+\eta^{2})(\theta_{t}^{2}+\phi_{t}^{2})\,,\quad \emph{Alternating\mathrel{\mathop{\ordinarycolon}}}\;\;\theta_{t}^{2}+\phi_{t}^{2}=\Theta(\theta_{0}^{2}+\phi_{0}^{2})$$

(12)

where $u_{t}=\Theta(v_{t})\Leftrightarrow\exists\alpha,\beta,t_{0}>0\text{ such that }\forall t\geq t_{0},\alpha v_{t}\leq u_{t}\leq\beta v_{t}$.

The uniform average $(\bar{\theta}_{t},\bar{\phi}_{t})\stackrel{{\scriptstyle\text{def}}}{{=}}\frac{1}{t}\sum_{s=0}^{t-1}(\theta_{s},\phi_{s})$ of the simultaneous updates (resp. the alternating updates) diverges (resp. converges to 0) as,

$$\emph{Simultaneous\mathrel{\mathop{\ordinarycolon}}}\;\,\bar{\theta}_{t}^{2}+\bar{\phi}_{t}^{2}=\Theta\left(\frac{\theta_{0}^{2}+\phi_{0}^{2}}{\eta^{2}t^{2}}(1+\eta^{2})^{t}\right)\!,\;\;\emph{Alternating\mathrel{\mathop{\ordinarycolon}}}\;\,\bar{\theta}_{t}^{2}+\bar{\phi}_{t}^{2}=\Theta\left(\frac{\theta_{0}^{2}+\phi_{0}^{2}}{\eta^{2}t^{2}}\right).$$
```

> [!notation]
> - $u_t$, $v_t$ — the two players' strategies at step $t$.
> - $\bar u_t$, $\bar v_t$ — their uniform averages over the first $t$ steps.
> - $s$ — the summation index of the uniform average.

## Proof

Appendix B.1 of [[gidel2019variational]]. The simultaneous update multiplies the squared norm by $1+\eta^2$. The alternating update has an update matrix with eigenvalues of modulus one under [[The alternating bilinear update has step size below two]], so its norm is comparable to the initial norm; telescoping the update equations gives the $1/t$ decay of the averaged iterates.

## Remarks

- This is a deterministic statement: no stochastic gradient or minibatch appears. It shows that alternation alone bounds the rotational dynamics of the bilinear game, without making the last iterate converge.
- The source generalizes the proposition to multidimensional unconstrained bilinear games in Appendix B.3. The page [[Noise in alternating gradient updates]] asks what happens when the gradients are replaced by stochastic minibatch estimates.
