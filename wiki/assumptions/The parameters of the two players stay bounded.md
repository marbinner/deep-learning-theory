---
type: assumption
summary: The parameters of the generator and of the discriminator stay in a bounded set over the whole run, typically ensured by the objective or a weight decay term.
axis: trajectory
source: "[[heusel2017gans]]"
locator: "Assumption (A5)"
review: draft
---

The parameter vectors $v_n$ of the generator and $u_n$ of the discriminator stay bounded over the whole run: there is a finite bound with

$$\sup_n \lVert v_n \rVert < \infty \qquad \text{and} \qquad \sup_n \lVert u_n \rVert < \infty .$$

```quote
$\sup_{n}\|\bm{\theta}_{n}\|<\infty$ and $\sup_{n}\|\bm{w}_{n}\|<\infty$.$\blacktriangleleft$
Typically ensured by the objective or a weight decay term.
```

> [!notation]
> - $v_n$ — the generator's parameters at step $n$, as in [[Two time-scale update rule]].
> - $u_n$ — the discriminator's parameters at step $n$, as in [[Two time-scale update rule]].

## Remarks

- The source says the condition is typically ensured by the objective or a weight decay term; it is a condition on the run, not on the setup, so it belongs to the trajectory.
- The source writes the two parameter vectors as `\bm{\theta}` and `\bm{w}`; this note writes them as $v$ and $u$, as in [[Two time-scale update rule]], because `$\theta$` and `$w$` are reserved symbols of the wiki.
- It is one of the conditions of [[The two time-scale update converges to a stationary local Nash equilibrium]], which the source states as assumptions (A1)–(A5) of its Appendix A2.1.