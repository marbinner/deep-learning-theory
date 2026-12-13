---
type: definition
kind: object
family: activation
summary: "The Snake activation: the input plus a squared sine of a scaled copy of it, a monotone periodic-biased activation proposed for periodic functions."
axis: architecture
source: "[[liu2020neural]]"
locator: "Section 3, Equation 3"
formula: "z + \\frac{1}{a}\\sin^{2}(a z)"
smooth: yes
monotone: yes
bounded: no
positively-homogeneous: no
polynomial: no
gated: no
review: draft
---

**The Snake activation** is the activation, named for the squared sine in it, that adds to its input the square of the sine of a scaled copy of the input:

$$\varphi(z) = z + \frac{1}{a}\sin^{2}(a z),$$

where $z$ is the input and $a$ is a parameter that controls the frequency of the periodic part: larger $a$ gives a higher frequency. At $a = 1$ it is $z + \sin^{2}(z)$, the function the source proposes as a fix for the failure of standard activations to extrapolate periodic functions, and the source gives an equivalent form, $z - \frac{1}{2a}\cos(2az) + \frac{1}{2a}$, from which it follows that the function is the identity plus a bounded periodic term: it is smooth, monotone increasing on the whole line, unbounded above and below, and not a polynomial. The source suggests letting $a$ be a learnable parameter for each preactivation value, so that it need not be determined by hand.

```quote
To easily address the proposed function, we propose to use $x+\sin^{2}(x)$ as an activation function, which we call the “Snake” function. One can augment it with a factor $a$ to control the frequency of the periodic part. Thus propose the Snake activation with frequency $a$

$$\mathrm{\textrm{Snake}}_{a}:=x+\frac{1}{a}\sin^{2}\left(ax\right)=x-\frac{1}{2a}\cos(2ax)+\frac{1}{2a},$$

We plot Snake for $a=0.2,\ 1,\ 5$ in Figure 3. We see that larger $a$ gives higher frequency.
```

> [!notation]
> - $z$ — one input to the activation function: a real number.
> - $a$ — the frequency parameter of the Snake activation, a positive constant.
> - $N$ — the width of the one-hidden-layer Snake network of Theorem 3, sent to infinity.

## Remarks

- The source writes the activation as `Snake_a(x)`, with `x` the input; the wiki writes the input of an activation as $z$ (see [[Notation]]) and the frequency as $a$, the source's own letter.
- The source's Table 1 records that the activation is monotone and (semi-)periodic. Its expansion around zero is Equation 4 (the source writes the input as $x$): $x+\sin^{2}(x)=x+x^{2}-\frac{x^{4}}{3}+o(x^{4})$, whose first non-linear term is the second order $x^2$, and the source notes in the same paragraph that the first non-linear order expansion for $x+\sin(x)$ is already third order; this distinguishes the two. The source hypothesizes that this second-order term gives Snake a better approximation property than $x+\sin(x)$, and states that $x+\sin(x)$, $x+\cos(x)$ and $x+\sin^2(x)$ have the same expressive power.
- The source proves that for every piecewise continuously differentiable periodic function $f$ of period $L$ there are parameters of a one-hidden-layer Snake network of width $N$ that converge to $f$ pointwise as $N \to \infty$, and uniformly when $f$ is continuous (Theorem 3), and it proposes an initialization scheme and a variance correction for the activation (Section 5, Proposition 1).
- `smooth` is `yes`: the source says nothing about differentiability of this activation directly, but the equivalent form $z - \frac{1}{2a}\cos(2az) + \frac{1}{2a}$ is a composition of smooth functions, and the source contrasts Snake with the non-monotone $\sin$ activation, whose use it argues makes optimization hard. `monotone` is `yes`, as the source's Table 1 marks it, and the derivative of the equivalent form, $1 + \sin(2az)$, is non-negative and vanishes only at isolated points.
- `bounded` is `no`: the identity term is unbounded. `positively-homogeneous` is `no`: scaling the input by a positive number does not scale the output by the same number, because of the periodic term. `polynomial` is `no` and `gated` is `no` in the sense of the catalogue: the function is not a polynomial of its input, and it does not multiply two projections of the input as the GLU variants do.
- The source notes that for standard tasks such as image classification, $0.2 \le a \le a_{\max}$ with $a_{\max} \approx 0.56045$ works well and it sets the default value of $a$ to $0.5$, while for tasks with expected periodicity larger values, usually from $5$ to $50$, tend to work well.
