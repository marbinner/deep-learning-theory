---
type: definition
kind: object
summary: A game between a minimizing player and a maximizing player of one value function of two strategy vectors, the two-player zero-sum game.
axis: objective
source: "[[mazumdar2019finding]]"
locator: "Section 2, Definition 1"
review: draft
---

A **two-player zero-sum game** is played between two players over strategy vectors $u$ and $v$ in $\mathbb{R}^{\mathrm{du}}$ and $\mathbb{R}^{\mathrm{dv}}$, through one value function $F$ of the two: the first player minimizes $F$ over $u$ and the second maximizes $F$ over $v$. A **local Nash equilibrium** is a pair $(u^\star, v^\star)$ that neither player can improve by moving alone,

$$F(u^\star, v) \le F(u^\star, v^\star) \le F(u, v^\star)$$

for all $u$ and $v$ in neighbourhoods of $u^\star$ and $v^\star$. The **differential Nash equilibrium** strengthens it with an alignment condition: the gradients of $F$ with respect to both players vanish at $(u^\star, v^\star)$, and the second derivative of $F$ in $u$ there is positive definite and in $v$ negative definite, so that the directions of positive and negative curvature are aligned with the two players' variables. The source reports, following Ratliff et al. (2013), that generically local Nash equilibria satisfy this stronger condition ([[mazumdar2019finding]], Section 2).

> [!notation]
> - $u$ — the strategy vector of the minimizing player, in $\mathbb{R}^{\mathrm{du}}$.
> - $v$ — the strategy vector of the maximizing player, in $\mathbb{R}^{\mathrm{dv}}$.
> - $\mathrm{du}$, $\mathrm{dv}$ — the dimensions of the two players' strategy spaces.
> - $F$ — the value function of the game: the minimizing player minimizes it and the maximizing player maximizes it.

```quote
We consider a two-player game, in which one player tries to minimize a function, $f:\mathbb{R}^{d}\rightarrow\mathbb{R}$, with respect to their decision variable $x\in\mathbb{R}^{d_{x}}$, and the other player aims to maximize $f$ with respect to their decision variable $y\in\mathbb{R}^{d_{y}}$, where $d=d_{y}+d_{x}$. [...] A point $(x^{*},y^{*})$ that satisfies

$$f(x^{*},y)\leq f(x^{*},y^{*})\leq f(x,y^{*}),$$

for all $x$ and $y$ in neighborhoods of $x^{*}$ and $y^{*}$ respectively. [...] As was shown in Ratliff et al. (2013), generically, local Nash equilibria will satisfy slightly stronger conditions, namely they will be differential Nash equilibria (DNE):

#### Definition 1 .

A strategy $(x^{*},y^{*})\in\mathbb{R}^{n}$ is a differential Nash equilibrium if:

- •

$D_{x}f(x^{*},y^{*})=0$ and $D_{y}f(x^{*},y^{*})=0$.

- •

$D^{2}_{xx}f(x^{*},y^{*})\succ 0$, and $D^{2}_{yy}f(x^{*},y^{*})\prec 0$.
```

## Remarks

- The source writes the game with one letter `f`, one player minimizing and the other maximizing it, and the strategy pair as `(x,y) \in \mathbb{R}^n`; this note writes the value $F$ and the two spaces apart, because $f$ is the model's output throughout the wiki.
- The definition is the game in general. A [[Generative adversarial game (definition)|generative adversarial game]] is one such game played by two networks, and the game of [[The generative adversarial game has its only optimum where the generator reproduces the data|that page's results]] is the same object in the space of distributions.
- The strategy spaces are Euclidean, as in [[mazumdar2019finding]]; [[domingoenrich2020mean]] takes them to be compact Riemannian manifolds without boundary (its Assumption 1), and its results are stated for that setting.
- A pure Nash equilibrium does not always exist: the mean-field analysis of [[domingoenrich2020mean]] notes that in continuous games such pairs may fail to exist, while mixed equilibria, distributions over the strategies, are guaranteed under compactness and continuity (Glicksberg's theorem, which the source cites). This definition is the pure one; the mixed one belongs to the mean-field results on [[Min-max optimization]].
- The alignment condition of the differential Nash equilibrium is what separates it from a [[Critical point|critical point]] of $F$ with an indefinite Hessian: at a differential Nash equilibrium the curvature in the minimizing player's directions is positive and in the maximizing player's negative, and a saddle point of $F$ that is not a local Nash equilibrium is a candidate attractor of the gradient dynamics ([[mazumdar2019finding]], Section 2.1); local minima or maxima of $F$ could also be such candidates ([[Two-player zero-sum games admit critical points that are not local Nash equilibria]]).
