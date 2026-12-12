---
type: result
summary: "Since the fit is linear in the labels, the theorem for noisy labels carries over to noiseless ones: the test error is the part of the target above the degree that the smaller of the sample size and the width resolves."
rigor: proved
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-12"
assumes: ["[[Inputs uniform on the sphere]]", "[[First-layer weights uniform on the sphere]]", "[[Noiseless labels]]", "[[Squared loss]]", "[[Random features model (definition)]]", "[[Exact minimizer of the training objective]]", "[[Activation with non-zero Hermite coefficients up to the resolved degree]]", "[[Sample size and width between powers of the dimension and a power apart]]"]
proof-uses: ["[[Random features ridge regression fits the polynomials of the degree that the smaller of the sample size and the width resolves]]"]
supports: ["[[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]]"]
models: ["[[Random features model]]"]
about: ["[[Limitations of the kernel regime]]"]
review: draft
---

Keep the setting of [[Random features ridge regression fits the polynomials of the degree that the smaller of the sample size and the width resolves]], with the same activation, sizes and penalties, but with [[noiseless labels]] $y_i = f^\star(x_i)$. Then the test error $R$ of the fit satisfies

$$R = \lVert \Pi_{> k} f^\star \rVert_{L_2}^2 + o_{d,\mathbb{P}}(1) \cdot \Bigl( \lVert f^\star \rVert_{L_2}^2 + \lVert \Pi_{> k} f^\star \rVert_{L^{2+\tau}}^2 \Bigr) .$$

This is the conjecture of [[ghorbani2021linearized]], [[The limiting factor in the random features model is the smaller of the number of samples and the number of neurons]], in the noiseless setting in which the wiki states it, for sizes a power of the dimension apart and a generic activation, and with one more term in the error: the norm of the remainder taken in $L^{2+\tau}$ and not only in $L_2$.

> [!notation]
> - $s$ — in the proof, the scale $\bigl( \lVert f^\star \rVert_{L_2}^2 + \lVert \Pi_{> k} f^\star \rVert_{L^{2+\tau}}^2 \bigr)^{1/2}$ of the target.
> - $g$ — in the proof, the target divided by its scale $s$.
> - $\hat{f}[y]$ — in the proof, the function that ridge regression on the random features fits to the vector of labels $y$.
> - $\xi$ — in the proof, a vector of $n$ independent standard normal labels, the noise alone.

## Proof

Fix the inputs and the random features. The output weights that ridge regression fits are a linear function of the vector of labels, so the fitted function $\hat{f}[y]$ is linear in $y$: $\hat{f}[y + y'] = \hat{f}[y] + \hat{f}[y']$ and $\hat{f}[c y] = c \hat{f}[y]$.

If $s = 0$, then $f^\star = 0$ in $L_2$, every label is zero almost surely, the fit is zero and $R = 0$. Otherwise let $g = f^\star / s$, so that $\lVert g \rVert_{L_2}^2 + \lVert \Pi_{> k} g \rVert_{L^{2+\tau}}^2 = 1$, and write $g(X)$ for the vector of its values at the inputs. Apply the result twice, with labels whose noise has variance one, $\sigma = 1$, and with the same inputs and features:

- for the target $g$, the labels are $g(X) + \xi$, and with probability tending to one $\lVert g - \hat{f}[g(X)] - \hat{f}[\xi] \rVert_{L_2}^2 = \lVert \Pi_{> k} g \rVert_{L_2}^2 + o(1)$;
- for the target $0$, the labels are $\xi$, and with probability tending to one $\lVert \hat{f}[\xi] \rVert_{L_2}^2 = o(1)$.

Both hold together with probability tending to one. By the triangle inequality in $L_2$,

$$\Bigl\lvert \, \lVert g - \hat{f}[g(X)] \rVert_{L_2} - \lVert g - \hat{f}[g(X)] - \hat{f}[\xi] \rVert_{L_2} \Bigr\rvert \le \lVert \hat{f}[\xi] \rVert_{L_2} = o(1),$$

and since $\lVert \Pi_{> k} g \rVert_{L_2} \le \lVert g \rVert_{L_2} \le 1$, squaring keeps the error $o(1)$: the noiseless test error of $g$ is $\lVert g - \hat{f}[g(X)] \rVert_{L_2}^2 = \lVert \Pi_{> k} g \rVert_{L_2}^2 + o_{d,\mathbb{P}}(1)$. By linearity the noiseless fit to $f^\star$ is $s \, \hat{f}[g(X)]$, so its test error is $s^2$ times that of $g$:

$$R = s^2 \lVert \Pi_{> k} g \rVert_{L_2}^2 + s^2 \, o_{d,\mathbb{P}}(1) = \lVert \Pi_{> k} f^\star \rVert_{L_2}^2 + o_{d,\mathbb{P}}(1) \cdot s^2 . \qquad \square$$

## Remarks

- The result applied to the target $0$ says that the fit to pure noise has vanishing test error: in this regime the random features model does not overfit the noise, which is why removing the noise changes nothing.
- The source is not explicit about the noise: its abstract and its simulations (Section 1.3) take $y_i = f^\star(x_i)$, while its Section 3.5 refers to the data model of the sections before it, where the labels carry Gaussian noise (Section 3), and the error it conjectures has no term for the noise. Either way the sizes and activations covered here are settled up to the extra term: with noise by [[Random features ridge regression fits the polynomials of the degree that the smaller of the sample size and the width resolves]], and without it by this note.
- What remains of the conjecture after this note: the term $\lVert \Pi_{> k} f^\star \rVert_{L^{2+\tau}}^2$ in the error, which the conjecture does not have and which is larger than $\lVert f^\star \rVert_{L_2}^2$ for a target whose high-degree part has heavy tails; sizes within a factor $d^{o(1)}$ of each other, where the fit interpolates at its threshold; and activations whose low-degree Hermite coefficients vanish.
