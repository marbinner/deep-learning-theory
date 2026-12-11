---
type: result
summary: In an isotropic convex body in d dimensions, all but a fraction that falls exponentially in the square root of d of the volume lies within a relative distance epsilon of the sphere of radius root d.
rigor: proved
kind: theorem
provenance: published
source: "[[vershynin2015estimation]]"
locator: "Theorem 3.2, part 2 (thin shell)"
assumes: ["[[Isotropic convex body]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
shows: ["[[Thin shell]]"]
about: "[[High-dimensional geometry]]"
review: draft
---

Let $\mathcal{K}$ be an [[isotropic convex body]] in $\mathbb{R}^d$ and let $u$ be a vector drawn uniformly from it according to the Lebesgue measure. Then for every $\varepsilon \in (0,1)$,

$$\mathbb{P}\left( \bigl\lvert \lVert u \rVert - \sqrt d \bigr\rvert > \varepsilon \sqrt d \right) \le C \exp\left( -c\, \varepsilon^{3} d^{1/2} \right),$$

where $C$ and $c$ are positive absolute constants.

```quote
Let $K$ be an isotropic convex body in $\mathbb{R}^{n}$, and let $X$ be a random vector
uniformly distributed in $K$. Then the following is true: [...] (Thin shell) For every $\varepsilon\in(0,1)$, one has

$$\mathbb{P}\left\{\Big|\|X\|_{2}-\sqrt{n}\Big|>\varepsilon\sqrt{n}\rule{0.0pt}{8.53581pt}\right\}\leq C\exp(-c\varepsilon^{3}n^{1/2}).$$

Here and later in this chapter, $C,c$ denote positive absolute constants.
```

> [!notation]
> - $\varepsilon$ — a small positive number.
> - $C$ — a positive absolute constant.
> - $c$ — a positive absolute constant.

## Proof

The source states the bound as part 2 of Theorem 3.2 and attributes it to Guédon and Milman, as an improved version of a result of Klartag; it does not prove it in the chapter (Section 3.2). The proof is in the paper it cites there, not in this source.

## Remarks

- The bound is non-asymptotic and holds at every dimension, with constants that do not depend on $d$: the statement restricts no sizes, which is why the regime is listed as one on which it does not depend.
- The source writes the dimension as `n`; this wiki writes the input dimension as $d$. The statement above translates the symbols and changes nothing else.
- The theorem has a second part, on the concentration of the norm above the sphere, which this note does not state; the page quotes only the thin shell, which is the part that the rest of the wiki uses.
- The body is a condition on the data and on nothing else: there is no target, model or algorithm in the statement, which is why those parts of the setup are listed as ones on which it does not depend.
