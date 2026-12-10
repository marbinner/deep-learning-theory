---
type: definition
kind: object
summary: A set of variables, a set of values for each, and a mechanism for each variable that fixes its value from a setting of all the variables.
source: "[[geiger2025causal]]"
locator: "Definition 5, with Remarks 6 and 7 and Definition 8"
review: draft
---

A **causal model** is a set of variables, a non-empty set of possible values for each variable, and a mechanism for each variable. A setting assigns one value to each variable, and the mechanism $g_V$ of a variable $V$ is a function from settings to values of $V$; a setting is a solution when every mechanism maps it to the value it already gives. The causal graph is read off the mechanisms: one variable is a parent of another when some setting of the other variables and two values of the first give two different values of the mechanism. A model in which no variable is its own ancestor is acyclic, and then it has a single solution; intervening on the input variables gives the solution for a chosen input.

```quote
A (deterministic) causal model is a pair $\mathcal{M}=(\Sigma,\{\mathcal{F}_{X}\}_{X\in\mathbf{V}})$, such that $\Sigma$ is a signature and $\{\mathcal{F}_{X}\}_{X\in\mathbf{V}}$ is a set of mechanisms, with $\mathcal{F}_{X}:\mathsf{Val}_{\mathbf{V}}\rightarrow\mathsf{Val}_{X}$ assigning a value to $X$ as a function of the values of all the variables, including $X$ itself. We write $\mathcal{F}_{\mathbf{X}}$ for $\{\mathcal{F}_{X}\}_{X\in\mathbf{X}}$. We will often break up the input argument to a mechanism into partial settings that form a total setting, e.g., $\mathcal{F}_{X}(\mathbf{y},\mathbf{z})$ for $\mathbf{Y}\cup\mathbf{Z}=\mathbf{V}$.
```

> [!notation]
> - $\mathcal{C}$ — a causal model.
> - $V$ — a variable of a causal model.
> - $g_V$ — the mechanism of $V$: the function that assigns it a value from a setting of all the variables.

## Remarks

- The source calls a model deterministic because its mechanisms are functions, not conditional distributions, and it takes no exogenous variables; both choices suit a neural network, whose forward pass is a function of its input and its weights (Section 2.1).
- The source writes the mechanism as a function of a total setting, including the value of the variable itself, and remarks that a mechanism that ignores some of its arguments induces the graph in the usual way (Remark 6). This note states the induced graph rather than the total-setting form, so that the two agree.
- The source writes the model as `M`, the set of variables as `V` and the mechanism of `X` as `F_X`; this note writes them $\mathcal{C}$, $V$ and $g_V$.
