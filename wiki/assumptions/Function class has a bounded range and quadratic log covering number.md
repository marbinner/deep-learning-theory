---
type: assumption
summary: The functions of the class are bounded in absolute value and the log covering number of the class on any sample is at most a constant over epsilon squared.
axis: architecture
source: "[[edelman2022inductive]]"
locator: "Lemma A.5"
uses: ["[[Covering number of a function class on a sample]]"]
review: draft
---

There are constants $A>0$ and $C_{\mathcal{F}}>0$ such that every function $f\in\mathcal{F}$ satisfies $\lvert f(x)\rvert\le A$ for all $x\in\mathcal{X}$, and for every $\varepsilon>0$ and every list of $n$ inputs $x_1,\dots,x_n\in\mathcal{X}$ the [[Covering number of a function class on a sample|covering number]] of $\mathcal{F}$ on that list satisfies

$$\log\mathcal{N}_\infty(\mathcal{F};\varepsilon;x_1,\dots,x_n)\le\frac{C_{\mathcal{F}}}{\varepsilon^2}.$$

```quote
Consider a function class $\mathcal{F}$ such that $|f|\leq A$ for all $f\in\mathcal{F}$ and $\log\mathcal{N}_{\infty}(\mathcal{F};\varepsilon;x^{(1)},\dots,x^{(m)})\leq C_{\mathcal{F}}/{\varepsilon}^{2}$ for all $x^{(1)},\ldots,x^{(m)}\in\mathcal{X}^{m}$. Then for any $\delta>0$, with probability at least $1-\delta$, simultaneously for all $f\in\mathcal{F}$,
```

> [!notation]
> - $A$ — the bound on the absolute value of every function in the class.
> - $C_{\mathcal{F}}$ — the constant of the quadratic bound on the log covering number.

## Remarks

- The source writes sample size `m` and the points $x^{(1)},\dots,x^{(m)}$; this note writes $n$ and $x_1,\dots,x_n$. The source's covering number has the same meaning as [[Covering number of a function class on a sample]], and the constants $A$ and $C_{\mathcal{F}}$ may depend on the class.
- This is the technical hypothesis that [[A covering-number bound implies a uniform generalization bound]] turns into a bound on the generalization gap. The covering-number bounds for transformers on this page are of exactly this form, with $C_{\mathcal{F}}$ read from the right-hand side times $\varepsilon^2$.
