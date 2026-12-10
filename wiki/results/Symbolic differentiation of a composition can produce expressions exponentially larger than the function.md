---
type: result
summary: Differentiating a composition symbolically repeats the subexpressions of the function, so the derivative can be exponentially larger than the function and correspondingly slower to evaluate.
rigor: heuristic
provenance: published
source: "[[baydin2018automatic]]"
locator: "Section 2.2"
about: ["[[Backpropagation]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
assumes: ["[[Objective is a composition of differentiable elementary operations]]"]
review: draft
---

A function built by composing other functions has subexpressions that its derivative also contains, and a differentiation rule that writes the derivative of a product or of a composition out in full copies them into both the value and the derivative. Applying the rules in that way can therefore produce an expression exponentially larger than the function it came from, and evaluating it takes correspondingly long. The problem is known as expression swell, and it is what accumulation — keeping the values of the intermediate results and combining the local derivatives as the computation proceeds — avoids, at the cost of storing those values.

```quote
Consider a function $h(x)=f(x)g(x)$ and the multiplication rule in Eq. 3. [...] If we just proceeded to symbolically differentiate $f(x)$ and plugged its derivative into the appropriate place, we would have nested duplications of any computation that appears in common between $f(x)$ and $\frac{d}{dx}f(x)$. Hence, careless symbolic differentiation can easily produce exponentially large symbolic expressions which take correspondingly long to evaluate. This problem is known as expression swell (Table 1).
```

## Derivation

The source does not prove it: it argues it in Section 2.2 and exhibits it in its Table 1, which differentiates successive iterates of the logistic map and writes the derivative of each both unsimplified and simplified: the unsimplified expressions grow with each iteration, while the simplified ones stay polynomials. Each differentiation step of a product duplicates the factors that the value and the derivative have in common, so the expression can grow by a constant factor at every step of a composition and therefore exponentially in the number of steps.

## Remarks

- The statement is about differentiating the expression, not about differentiating the function: the derivative is the same either way, and the two differ in the size of the expression that is written down and in the time it takes to evaluate.
- Expression swell is what the reverse mode avoids: [[Reverse-mode differentiation computes a gradient at a constant multiple of the cost of the function]] is the same derivative obtained at the cost of the function itself, by keeping the intermediate values rather than writing them out, and [[The backward pass keeps the intermediate values of the forward pass]] is the storage that costs.
- The source's table is a chain of compositions of one function with itself; the duplication it shows happens wherever a value is used in more than one place of the expression, which is what makes the derivative of a deep composition large.
