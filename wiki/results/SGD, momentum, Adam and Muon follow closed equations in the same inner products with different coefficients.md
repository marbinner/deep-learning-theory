---
type: result
summary: "For losses of finitely many projections of Gaussian-mixture inputs, the inner products of the weights, teachers and class means close under SGD, momentum, Adam and Muon alike, each with its own drift and noise terms."
rigor: proved
kind: proposition
provenance: published
source: "[[jagannath2026highdimensional]]"
locator: "Propositions 9.2 and 9.3; Assumption 9.1"
assumes: ["[[Smooth loss of a fixed number of input projections]]", "[[Isotropic Gaussian mixture with a fixed number of bounded means]]", "[[Online batches from the data distribution]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps of order one over the learning rate]]"]
uses: ["[[Moving-average online algorithm]]"]
proof-uses: ["[[Momentum, Adam and Muon drive closed summary statistics along an ordinary differential equation]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]", "[[Gaussian mixture classification]]"]
about: ["[[Effective dynamics of summary statistics]]"]
quantity: ["[[Order parameters of a teacher-student model]]"]
review: draft
---

Collect the trained weight vectors, the fixed teacher vectors and the class means in one list $v_1, v_2, \dots$, with the trained vectors first, and let $G_{ij} = v_i^\top v_j$. Let $a$ be the vector of the other trained parameters, such as a second layer. Train by online SGD, momentum, Adam or Muon with $\eta = c_\eta / d$. If $(G, a)$ converges in law at the start, then on bounded intervals of the time $t = \eta \times$ steps it converges in law to the solution of a closed system of the form

$$\frac{\mathrm{d}G_{ij}}{\mathrm{d}t} = -F_{ij} - F_{ji} + c_\eta D_{ij} \quad (i, j \text{ trained}), \qquad \frac{\mathrm{d}G_{ij}}{\mathrm{d}t} = -F_{ij} \quad (i \text{ trained}, j \text{ not}),$$

with an equation of the first order for $a$. The functions $F$ and $D$ depend on $(G, a)$ alone. They are expectations over a Gaussian vector of fixed dimension, and they differ between the algorithms.

For Adam this needs in addition that the starting weights, the teachers and the class means are [[Weights, teachers and class means spread over the coordinates|spread over the coordinates]], with an exponent below $1/2$. For SGD and Muon it does not.

```quote
Apply Exact MUON or fixed-$K$ MUON–NS$K$ to the first layer, with $\beta_{M}\in[0,1)$. If $s>0$, apply either SGD or coordinatewise ADAM with its own fixed parameters $\beta_{1,w},\beta_{2,w}\in[0,1)$ and $\epsilon_{w}>0$ to $w$. If $\boldsymbol{u}(\theta_{0})\Rightarrow\nu$, the statistics converge to the system 9.9 with $F=F^{\mathsf{R}}$, $\mathcal{D}=\mathcal{D}^{\mathsf{R}}$, and the corresponding dynamics for the second layer $\dot{w}_{\nu}$.
```

> [!notation]
> - $v_i$ — the trained weight vectors, the teacher vectors and the class means, in one list.
> - $G_{ij}$ — the inner product of the vectors $i$ and $j$ of this list.
> - $a$ — the vector of the trained parameters that do not multiply the input.
> - $F_{ij}$ — the part of the drift that comes from the mean search direction of the algorithm.
> - $D_{ij}$ — the part of the drift that comes from the noise and the memory of the search direction.

## Proof

Section 9 of the source: it checks the conditions of the general theorem. For Adam, the $d$ coordinates of the search direction are averaged one by one, which is where the spread over the coordinates is used. For Muon, the regularized Gram matrix of the averaged gradient concentrates, because it has a fixed size.

## Remarks

- The population risk is a function of $(G, a)$, so its path converges as well (Eq. (9.16)). The training risk plays no role: every example is used once.
- The source compares the algorithms by solving these equations numerically for logistic regression on Gaussian mixtures and for a two-layer network on the [[Exclusive-or Gaussian mixture]] with a smooth activation. No algorithm is best at all times there: the learning curves cross. In its run on the exclusive-or task Muon ends at the lowest risk of the three, although SGD and Adam reach a better alignment with the class means (Section 3.1 and Figure 3).
- The activation has to be smooth. The ReLU is not covered.
