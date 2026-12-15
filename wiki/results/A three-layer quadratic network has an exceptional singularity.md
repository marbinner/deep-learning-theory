---
type: result
summary: "The fully connected network with widths 2,2,2,2 and quadratic activations has a singular point of its neurovariety realized by three orbits of full parameters outside the architectural degeneration locus."
rigor: proved
kind: proposition
provenance: published
source: "[[graziani2026exceptional]]"
locator: "Section 3"
independent-of: [data, target, initialization, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
uses: ["[[Exceptional singularity]]"]
review: draft
---

Let $Y$ be the fully connected network over $\mathbb{C}$

$$Y\colon \mathbb{C}^2 \to \mathbb{C}^2 \to \mathbb{C}^2 \to \mathbb{C}^2$$

with widths $(2,2,2,2)$ and activation degrees $(2,2)$, so that each hidden layer squares its coordinates and there are no biases. Let $a_1,a_2$ be coordinates on the input space and set

$$u = a_1^2+a_2^2, \qquad v = a_1^2-a_2^2, \qquad q = \bigl(u^2, v^2\bigr).$$

Then the fiber of the realization map of $Y$ over $q$ consists of exactly three orbits of full parameters, $q$ does not lie in the architectural degeneration locus of $Y$, and $q$ is a singular point of the neurovariety of $Y$ of dimension $8$; hence $q$ is an [[Exceptional singularity|exceptional singularity]] of $Y$. The network $Y$ is reduced and generically finitely identifiable, and the singularity at $q$ is a node.

```quote
## 3 A low dimensional example of an exceptional singularity

Throughout this section

$$Y:\mathbb{C}^{2}\longrightarrow\mathbb{C}^{2}\longrightarrow\mathbb{C}^{2}\longrightarrow\mathbb{C}^{2}$$

is the fully connected network with activation degrees $\boldsymbol{\underline{r}}=\left(2,2\right)$.
This network appears in [18, Example 4.6], where the ideal of
$\mathcal{F}\left(Y\right)$ is presented by the $5\times 5$ minors of a $5\times 6$ matrix
under the expectation that $\dim\mathcal{F}\left(Y\right)=8$, which will follow from our computation.
We fix coordinates $x,y$ on $Y_{\mathrm{in}}^{\ast}$ and take the canonical basis of $Y_{\mathrm{out}}$, and consider the point $p$ for which two inequivalent full representations were observed in [31, Example 41]: set

$$u=x^{2}+y^{2},\qquad v=x^{2}-y^{2},\qquad p=\left(u^{2},v^{2}\right)\in\left(\Sym^{4}\left(\mathbb{C}^{2}\right)^{\ast}\right)^{2}.$$

We determine that its whole fibre consists of three orbits, and we prove that $p$ is a singular point of the neurovariety lying outside the architectural degeneracy locus. We shall prove that $p\in\mathcal{E}\left(Y\right)$.
[...]
Since $\Phi_{Y}$ factors through $\mathcal{F}\left(Y\right)$, both $T_{w}$ and $\tau$ lie in $T_{p}\mathcal{F}\left(Y\right)$, and $\tau\notin T_{w}$ by (3.4). Hence, by (3.3) and (3.1),

$$\dim T_{p}\mathcal{F}\left(Y\right)\ \geq\ \dim\left(T_{w}+\left\langle\tau\right\rangle\right)=9\ >\ 8\ \geq\ \dim\mathcal{F}\left(Y\right),$$

so $p$ is a singular point of $\mathcal{F}\left(Y\right)$. It lies in $\Phi_{Y}\left(\mathcal{W}^{\circ}\right)$ and it does not lie in $\mathcal{D}_{\mathrm{arch}}\left(Y\right)$, since $u^{2}$ and $v^{2}$ are not proportional and (3.5) holds. Therefore $p\in\mathcal{E}\left(Y\right)$. For the remaining assertions, $Y$ is fully connected and $w\in\mathcal{W}^{\circ}$, in particular $\mathcal{W}^{\circ}\neq\emptyset$ so

$$\rk d\Phi_{Y,w}=8=\dim\mathfrak{W}\left(Y\right)$$

in view of (3.3); so $w$ is a good parameter and Corollary 1.24 therefore yields $\dim\mathcal{F}(Y)=8$ and shows that $Y$ is generically finitely identifiable and reduced.
```

> [!notation]
> - $Y$ — the fully connected quadratic network with widths $(2,2,2,2)$.
> - $a_1$ — first coordinate on the two-dimensional input space; the source writes it $x$.
> - $a_2$ — second coordinate on the two-dimensional input space; the source writes it $y$.
> - $u$ — the quadratic form $a_1^2+a_2^2$.
> - $v$ — the quadratic form $a_1^2-a_2^2$.
> - $q$ — the point $(u^2,v^2)$ in the ambient space of pairs of binary quartics; the source writes it $p$.

## Proof

The source computes the fiber in Section 3 and Lemma 3.1. A direct substitution exhibits three full parameters $w,w',w''$ over the point, and Lemma 3.1 shows that every parameter over it lies in one of their three orbits, all contained in the full locus. The tangent space at $w$ has dimension $8$; a tangent vector from the branch through $w'$ lies outside it, so the tangent space to the neurovariety at the point has dimension at least $9$ while the neurovariety has dimension at most $8$ from the parameter count. A closed subset of pairs of proportional quartics contains the image of all non-full parameters but not the point, so the point lies outside the architectural degeneration locus, and the rank computation at $w$ gives dimension $8$ and generic finite identifiability. The fiber has three unramified points, which makes the singularity a node.

## Remarks

- This is a small-dimensional explicit example in the source of an exceptional singularity; the point lies outside the architectural degeneration locus and is realized by three orbits of full parameters, so no rank drop or redundant neuron explains the singularity.
- The source generalizes the construction to fully connected networks with a quadratic block, conditional on a tangent-image dimension inequality that it verifies in exact arithmetic on nineteen architectures (Theorem 4.4 and Remark 4.5).
- The mechanism relies on the quadratic activation: for activation degrees at least $3$ in the relevant block the source notes that Fermat's last theorem for polynomials removes the extra powers (Remark 3.3).

> [!notation]
> - $\mathbb{C}$ — the complex numbers.
