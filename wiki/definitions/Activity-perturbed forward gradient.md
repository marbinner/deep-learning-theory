---
type: definition
kind: object
summary: A forward-gradient estimator for a weight that perturbs postsynaptic pre-activations and reweights the directional derivative by presynaptic activity.
axis: algorithm
source: "[[ren2023scaling]]"
locator: "Section 3.3, Eq. (3)"
uses: ["[[Forward gradient]]"]
review: draft
---

Consider a weight $W_{ij}$ from presynaptic unit $i$ to postsynaptic unit $j$. Let $h_i$ be the presynaptic activity, let $a_j$ be the postsynaptic pre-activation, and let $u_j$ be a perturbation of it with independent entries of zero mean and unit variance. The **activity-perturbed forward gradient** is

$$\hat g_a(W_{ij}) = h_i \Bigl(\sum_{j'} \frac{\partial \mathcal{L}}{\partial a_{j'}} u_{j'}\Bigr) u_j,$$

where $\sum_{j'} (\partial \mathcal{L}/\partial a_{j'})u_{j'}$ is computed with one forward-mode directional derivative.

> [!notation]
> - $\hat g_a(W_{ij})$ — the activity-perturbed forward-gradient estimator of the derivative of $\mathcal{L}$ with respect to the weight $W_{ij}$.
> - $h_i$ — the activity of presynaptic unit $i$.
> - $a_j$ — the pre-activation of postsynaptic unit $j$.
> - $u_j$ — the random perturbation of the pre-activation of postsynaptic unit $j$.

```quote
An alternative to perturbing the weights is to instead perturb the activities, which can reduce the number of perturbation dimensions per example.
Activity perturbation was originally explored in Le Cun et al. (1988); Widrow & Lehr (1990) under restrictive assumptions. Here, we introduce a general way to estimate gradients using activity perturbation.
It is potentially biologically plausible, since it could correspond to perturbation of the conductance in each neuron (Fiete & Seung, 2006). Here, we focus on a discrete-time rate-based formulation for simplicity. Let $x_{i}$ denote the activity of the $i$-th pre-synaptic neuron and $z_{j}$ denote that of the $j$-th post-synaptic neuron before the non-linear activation function, and $u_{j}$ be the perturbation of $z_{j}$. The activity-perturbed forward gradient estimator is

$\displaystyle\textstyle g_{a}(w_{ij})=x_{i}\left(\sum_{j^{\prime}}\nabla z_{j^{\prime}}u_{j^{\prime}}\right)u_{j},$

(3)

where the inner product between $\nabla\mathbf{z}$ and $\mathbf{u}$ is again computed by using forward-mode AD.
```

## Remarks

The source writes the presynaptic activity as `x_i`, the pre-activation as `z_j` and the estimator as `g_a(w_ij)`. This note uses $h_i$ and $a_j$ to keep $x$ for an input and to follow the wiki's symbol for an activation; the weight is written as an entry of a weight matrix.
