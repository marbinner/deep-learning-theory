---
type: definition
kind: quantity
summary: The smallest cost of the parameters of a model that realize a function, extended to functions that the model only approximates.
source: "[[ongie2026representation]]"
locator: "Section 3, Eqs. (3.2)–(3.5)"
review: draft
---

Let $f_\theta$ be the function that a model with parameters $\theta$ computes, and let $C(\theta)$ be a cost on its parameters. The **representation cost** of a function $f$ for that model and cost is the smallest cost of any parameter vector that realizes $f$ exactly; its **extended representation cost** $R_{\mathrm{rep}}(f)$ is the lower limit of that smallest cost over the functions that approach $f$, in the topology of the ambient function space. The **native space** of the model and the cost is the set of functions whose extended representation cost is finite. The native space together with the cost is the function-space object that the source says captures the inductive bias induced by the model and the parameter cost.

$$R_{\mathrm{rep}}(f)=\liminf_{g\to f}\ \inf_{\theta:\,f_\theta=g} C(\theta)$$

The cost is a choice as much as the architecture is: a squared Euclidean norm on the weights, a path norm or an $\ell_1$ norm of a readout are different costs on the same functions, and different costs can induce different native spaces ([[ongie2026representation]], Section 1). They need not differ: the squared Euclidean norm on the non-bias weights and the $\ell_1$ norm of the readout at unit-norm hidden weights induce the same representation cost ([[savarese2019infinite]], Section 2, Eqs. (4)–(5)).

> [!notation]
> - $C(\theta)$ — the cost of the parameters $\theta$ of a model: a non-negative number that the representation cost minimizes.
> - $R_{\mathrm{rep}}(f)$ — the extended representation cost of the function $f$ for a fixed model and parameter cost.
> - $g$ — a function in the ambient function space, approaching $f$ in the limit that defines the extended cost.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert\cdot\rVert_{\mathrm{F}}$.

```quote
Given a parameter cost $C:\Theta\to[0,+\infty)$, the parametric representation cost is the function $R_{\Theta}:\mathcal{F}_{\Theta}\to[0,+\infty)$ defined by

$$R_{\Theta}(f)=\inf_{\begin{subarray}{c}\theta\in\Theta\\
f=f_{\theta}\end{subarray}}C(\theta),\quad f\in\mathcal{F}_{\Theta}.$$

(3.2)

Thus, $R_{\Theta}(f)$ is the smallest parameter cost among all parameterizations that realize the same function $f$. [...] The extended representation cost is defined by

$$R(f)\coloneqq\overline{R_{\Theta}}(f)=\liminf_{g\to f}R_{\Theta}(g),\quad f\in\mathcal{B}.$$

(3.4)

The associated native space is

$$\mathcal{F}\coloneqq\dom(R)=\{f\in\mathcal{B}\>\colon\>R(f)<+\infty\}.$$

(3.5)

The pair $(\mathcal{F},R)$ is the function-space object induced by the parametric model and the parameter cost.
```

## Remarks

- The source writes the parametric and the extended cost as `R_{\Theta}` and `R`; this note writes the extended one $R_{\mathrm{rep}}$, because $R$ is the risk throughout this wiki. It works in an ambient dual Banach space and closes the parametric cost by lower semicontinuity there (Section 3); [[savarese2019infinite]] takes the same construction for two-layer ReLU networks with convergence in the supremum norm (Section 2, Eqs. (4)–(6)).
- For a [[Two-layer ReLU network with a free hidden bias]] whose non-bias weights are $W^{(1)}$ and $w^{(2)}$, the cost of [[savarese2019infinite]] is $C(\theta)=\frac{1}{2}\bigl(\lVert W^{(1)}\rVert_{\mathrm{F}}^2+\lVert w^{(2)}\rVert_2^2\bigr)$, the hidden biases and the output bias being free; the source writes them `\mathbf{b}^{(1)}` and `b^{(2)}`. That is the case the results of this wiki are about; the definition above is the general one.
- The extended cost is not the cost of a function that the model represents exactly: a function can have finite extended cost while no finite network represents it, because the networks of growing width only approach it ([[savarese2019infinite]], Section 2).
