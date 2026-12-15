---
type: result
summary: "A J-head softmax attention layer with a single query token, read by a degree-D polynomial threshold function, computes a Boolean function only when D times J is at least the threshold degree of the function."
rigor: proved
kind: theorem
provenance: published
source: "[[hsuxu2026attention]]"
locator: "Theorem 2"
assumes: ["[[Single query token with unbounded dimensions and precision]]"]
independent-of: [data, initialization, objective, algorithm]
models: []
architectures: ["[[Transformers]]"]
about: ["[[Expressivity of transformers]]"]
review: draft
---

Under [[Single query token with unbounded dimensions and precision|a single query token with unbounded dimensions and precision]] — standard softmax attention, one query vector standing for a `[CLS]` token alongside the $N$ input tokens, the $J$ heads' outputs summed, the value dimension and the bit precision unrestricted — let $f:\{0,1\}^{N}\to\{-1,1\}$ have threshold degree $\tau$, the least degree of a real polynomial that has the sign of $f$ on the Boolean cube. If a polynomial $R$ of degree $D$ in the $J$ summed attention outputs decides $f$ — its sign is $f(x_{1},\dotsc,x_{N})$ on every input — then

$$D\cdot J\;\geq\;\tau.$$

In particular the $N$-bit XOR (parity) function, whose threshold degree is $N$, needs $D\cdot J\geq N$: a degree-$D$ readout of $J$ heads cannot compute it unless $D\cdot J\geq N$. The proof represents each head's scalar output as a rational function over the finite token space — the representation of Kozachinskiy, Steifer and Wałęga — and appeals to the known threshold degree of parity; the argument gives a lower bound for any Boolean function in terms of its threshold degree. The bound is tight: the source's Theorem 3 constructs, for every $D$ and $J$ with $D\cdot J\geq\tau$ and every symmetric $f$ of threshold degree $\tau$, a $J$-head layer with value dimension at most $\min\{D,\,2\max\{1,\lceil\log_{2}J\rceil\}+2\}$ and a degree-$D$ readout that decides it.

```quote
For the second scenario, we generalize the results of Viswanathan [...] from two-bit XOR to [...] bit XOR for all [...] Similar to the result of Viswanathan [...] for the two-bit XOR, Theorem 2 and Corollary 1 do not restrict the dimension or bit precision level of the value vectors [...]
```

> [!notation]
> - $J$ — the number of heads of the layer; the source writes it `H`, which this wiki gives to the Hessian.
> - $D$ — the degree of the polynomial threshold readout; the source writes it `D`.
> - $\tau$ — the threshold degree of the Boolean function being computed; the source writes it `T`, which this wiki gives to the number of loops of a looped transformer.
> - $N$ — the number of input bits; the source writes it `n`, which this wiki gives to the number of training examples.

## Proof

The source's proof (Section 5) has two steps. Step 1: over the finite token space $\{0,1\}$, each attention head's scalar output is a rational function — a ratio of two affine functions of the input bits — the representation Kozachinskiy, Steifer and Wałęga used for attention heads; the sum of the $J$ head outputs is a sum of $J$ such ratios. Step 2: the degree-$D$ readout $R$ of the summed output, composed with the rational representation, gives a polynomial of degree at most $D\cdot J$ that sign-represents $f$ (the denominators are positive and can be cleared), so $D\cdot J\geq\deg_{\pm}(f)=\tau$; for parity $\tau=n$, giving Corollary 1.

## Remarks

- The bound is unconditional in the analog resources: Theorem 2 and Corollary 1 of the source restrict neither the dimension nor the bit precision of the value, key and query vectors, so heads cannot be traded for either.
- The bound is about a readout of degree $D$ after the layer, not about the layer alone: the paper's Appendix D extends part of the first bound (its Theorem 1, the min/max scenario) to Lipschitz families of classifiers.
- At $D=1$ the bound agrees with the symmetric characterization of [[viswanathan2026formally]]: the least $J$ for a symmetric function is its threshold degree, as [[Parity on N bits needs exactly N heads in one attention-only layer]] records for parity.
- The source leaves open whether the value dimension of its Theorem 3 can be improved below $O(\min\{D,\log J\})$ for intermediate $D$.