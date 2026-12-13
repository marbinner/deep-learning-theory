---
type: definition
kind: object
family: activation
summary: "The hard swish: the input multiplied by a piecewise-linear ramp over the interval from minus three to three and capped outside it, the hard, cheaper counterpart of swish."
axis: architecture
source: "[[howard2019searching]]"
locator: "Section 5.2"
formula: "x\\,\\frac{\\max(0, \\min(x + 3, 6))}{6}"
smooth: no
monotone: no
bounded: no
positively-homogeneous: no
polynomial: no
gated: no
built-from: "[[SiLU]]"
review: draft
---

**The hard swish** (h-swish) is the activation

$$\varphi(x) = x\,\frac{\max\{0, \min(x + 3, 6)\}}{6},$$

which multiplies its input by a piecewise-linear hard version of the logistic sigmoid: the factor is $0$ at or below $-3$, rises with slope $1/6$ from $-3$ to $3$, where it reaches $1$, and is $1$ at or above $3$. It is the hard counterpart of the [[SiLU]], which multiplies the input by the true sigmoid: the source introduces it as "a modified version of the recent swish nonlinearity, which is faster to compute and more quantization-friendly", replacing the sigmoid with "its piece-wise linear hard analog", and reports that in its experiments the hard versions of sigmoid and swish showed no discernible difference in accuracy, with the advantage that optimized implementations of the capped rectifier are available on virtually all software and hardware frameworks. The source also reports that it uses the hard swish only in the second half of the MobileNetV3 models, and that a similar version of hard-swish had recently been proposed (in the source's reference [2], whose reference list prints the second author's name as "Vishawanth"; the name is written here as the published record of that paper writes it, "Viswanath").

```quote
We also introduce a new nonlinearity, h-swish, a modified version of the recent swish nonlinearity, which is faster to compute and more quantization-friendly. [...] We replace sigmoid function with its piece-wise linear hard analog: $\frac{\operatorname{ReLU6}(x+3)}{6}$ similar to [11, 44]. The minor difference is we use $\operatorname{ReLU6}$ rather than a custom clipping constant. Similarly, the hard version of swish becomes $$\operatorname{h-swish}[x]=x\frac{\operatorname{ReLU6}(x+3)}{6}$$

A similar version of hard-swish was also recently proposed in [2]. [...] In our experiments, we found hard-version of all these functions to have no discernible difference in accuracy, but multiple advantages from a deployment perspective. First, optimized implementations of $\operatorname{ReLU6}$ are available on virtually all software and hardware frameworks.
```

## Remarks

- The source writes the activation as `h-swish[x] = x ReLU6(x+3)/6`, where `ReLU6` is the rectifier capped at six, [[ReLU6]]; this note writes it with $\max\{0, \min(\cdot, 6)\}$ in place of `ReLU6`, and it writes the input as $x$.
- The function is piecewise linear with three pieces: zero on the half-line $x \le -3$, the straight line $x(x+3)/6$ between $-3$ and $3$, and the identity for $x \ge 3$. It is continuous, but not differentiable at $x = -3$ and at $x = 3$, so it is not smooth; it is not monotone, being $0$ on $x \le -3$ and negative in between, with its smallest value $-3/8$ at $x = -3/2$; it is unbounded above, growing like the identity, so it is not bounded; it is not a polynomial, it being piecewise linear; and scaling the input does not scale the output by the same factor, so it is not positively homogeneous. It multiplies its input by a nonlinearity of that same input, not by a second linear projection of it, so, as for the [[SiLU]], `gated` is `no` in the sense of the catalogue.
- The properties in the box are read off the formula and are not claims of the source; the source states none of them in words.
- The source uses the hard swish in the MobileNetV3 models at the initial filter layer, in the second half of the network and in the last layers (Sections 5.1 and 5.2, Tables 1 and 2), and reports that in its ablation on MobileNetV3-Large it adds about one millisecond over the rectifier with an optimized implementation (Section 6.2.1).
- The source places the hard swish in the second half of the model because the cost of applying a nonlinearity falls as the resolution drops going deeper (Section 5.2), and it separately reports finding that most of the benefits of swish are realized by using it only in the deeper layers.
- The constants $-3$, $6$ and $1/6$ are those the source states; it says its choice of constants was motivated by simplicity and by being a good match to the original smooth version.
