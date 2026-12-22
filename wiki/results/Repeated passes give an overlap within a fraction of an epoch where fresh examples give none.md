---
type: result
summary: "For a single-index target with generative exponent one and information exponent at least two, the mean-field limit of multi-pass SGD has a non-zero overlap at all small enough times, while online SGD with as many examples has none."
rigor: heuristic
provenance: published
source: "[[fan2026highdimensional]]"
locator: "Remark 3.1"
assumes: ["[[Small random batches of one sample with a learning rate proportional to the batch size]]", "[[Independent design entries with all moments bounded]]", "[[Proportional growth of the sample and the input dimension]]", "[[A fixed number of epochs as the dimension grows]]", "[[Single-index models (definition)]]", "[[Squared loss]]", "[[Coordinates of the start and of the teacher with a joint limiting law]]", "[[Loss gradient of linear growth with two bounded derivatives]]"]
uses: ["[[Generative exponent]]", "[[Information exponent (definition)]]"]
proof-uses: ["[[Multi-pass SGD with small batches converges to a mean-field process driven by a Poisson clock]]"]
frameworks: ["[[Dynamical mean-field theory]]"]
models: ["[[Single-index models]]"]
about: ["[[Data reuse in multi-index learning]]", "[[Effective dynamics of summary statistics]]"]
quantity: ["[[Order parameters of a teacher-student model]]"]
review: draft
---

Fit one neuron with the squared loss and no penalty to labels from a single-index target whose direction is uniform on the sphere, starting from weights that are independent of it. Suppose that the information exponent of the target is at least two and its generative exponent is one.

- **Fresh examples.** In the limit $d \to \infty$ the overlap of online SGD with the direction is zero after $\tau d$ steps, for every fixed $\tau$.
- **Repeated examples.** Let batches be drawn from one sample with $n/d \to \omega$, for any $\omega > 0$. In the limit, the overlap as a function of the number of epochs has first derivative zero at the start and, for a generic activation, a second derivative that is not zero. The overlap is therefore non-zero at all small enough positive times. The source does not say which sign it has.

```quote
Thus $\bm{\theta}^{*}$ is learnable by multi-pass SGD with any linear sample size $n\asymp d$ and $k=tn$ iterations, for any small $t>0$ fixed irrespective of $(n,d)$.
```

> [!notation]
> - $\tau$ — the number of steps of online SGD divided by the input dimension.

## Derivation

The source differentiates the mean-field equations at time zero. In a short time $t$ an example is drawn twice with a probability of order $t^2$, and the overlap that the second draw produces is of the same order. The leading coefficient is $-\mathbb{E}[z^\star\, a(q - c\, a(q))]$ up to a positive factor. Here $z^\star$ is the projection of an input on the target direction, $q$ is its projection on the starting weights, $c$ is a positive constant, and $a$ is the derivative of the loss in the projection on the weights. As a polynomial in the coefficients of the activation this is not identically zero when the generative exponent is one, so it vanishes only for exceptional activations.

> [!notation]
> - $z^\star$ — the projection of an input on the direction of the target.
> - $q$ — the projection of an input on the starting weights.
> - $a$ — the derivative of the loss on one example as a function of the projection of the input on the weights.
> - $c$ — a positive constant, the size of the jump that one draw makes.

## Remarks

- This is a calculation in a remark and not a theorem of the source, which is why it is recorded as heuristic. It rests on the theorem for the mean-field limit. "Generic" means almost all coefficients of a polynomial activation, followed by a Lipschitz approximation. The source says that a language model was used to compute the derivatives at time zero.
- The first half agrees with the theorems on online SGD, which needs more than order $d$ examples for these targets. The second half extends to mini-batches what was known for full batches that are used twice ([[Two reused-batch gradient steps learn the complement of the polynomial-invisible subspace]]).
- The overlap in a short time $t$ is of order $t^2$. The calculation does not say how large it becomes, or how many examples are best.
