---
type: definition
kind: object
family: positional-encoding
summary: A method that extends the context window of a rotary-embedding language model by scaling its rotary angles unevenly across dimensions and dividing the attention logits by a temperature.
axis: architecture
source: "[[peng2023yarn]]"
locator: "Definition 1, Section 3.2, Eqs. (12)-(13); Definition 2, Section 3.3, Eqs. (14)-(15)"
scheme: rotary
learned: no
applied-to: queries-and-keys
variant-of: "[[RoPE]]"
review: draft
---

**YaRN** (*Yet another RoPE extensioN method*) is a method that extends the context window of a language model whose positions are encoded by the [[Rotary position embedding|rotary position embedding]], when the model is fine-tuned on a small amount of longer-context data or, with the inference-time variant called Dynamic Scaling, without fine-tuning at all. It makes two changes to such a model. First, instead of scaling every rotary angle by the same factor $1/\rho$, which is what position interpolation does and where $\rho$ is the ratio of the extended context length to the one the model was trained on, it leaves the angles of the high-frequency dimensions — those whose wavelength $2\pi c^{2j/d_{\text{head}}}$ is much shorter than the trained context — unchanged, scales the angles of the low-frequency dimensions, whose wavelength is at least the trained context, by the full factor $1/\rho$, and interpolates by a linear ramp between the two thresholds $\alpha_{\mathrm{lo}}$ and $\alpha_{\mathrm{hi}}$:

$$\omega_j \mapsto \bigl(1-\psi(r_j)\bigr)\frac{\omega_j}{\rho} + \psi(r_j)\,\omega_j, \qquad \psi(r) = \begin{cases} 0, & r < \alpha_{\mathrm{lo}}, \\ 1, & r > \alpha_{\mathrm{hi}}, \\ \dfrac{r-\alpha_{\mathrm{lo}}}{\alpha_{\mathrm{hi}}-\alpha_{\mathrm{lo}}}, & \text{otherwise}, \end{cases}$$

where $r_j$ is the number of rotations that dimension $j$ makes within the trained context. Second, every attention logit is divided by a temperature $T$ before the softmax, which the paper carries out by scaling the query and the key by $\sqrt{1/T}$ through the rotary embedding itself, and for LLaMA and Llama 2 it recommends $\sqrt{1/T} = 0.1\log \rho + 1$.

> [!notation]
> - $\rho$ — the scale factor: the ratio of the extended context length to the length the model was trained on, greater than one.
> - $r_j$ — the number of rotations that dimension $j$ makes within the trained context: the trained context length divided by the wavelength $2\pi c^{2j/d_{\text{head}}}$ of the dimension.
> - $\alpha_{\mathrm{lo}}$, $\alpha_{\mathrm{hi}}$ — the two thresholds of the ramp: dimensions with $r_j < \alpha_{\mathrm{lo}}$ are interpolated by the full factor $1/\rho$, and those with $r_j > \alpha_{\mathrm{hi}}$ are left unchanged.
> - $\psi$ — the ramp that weights the interpolation between the two thresholds.
> - $T$ — the temperature of the attention softmax.

```quote
By the "YaRN method", we refer to a combination of the attention scaling in Eq. 14 and the "NTK-by-parts" interpolation introduced in Section 3.2.

For LLaMA and Llama 2 models, we recommend the following values:

$\displaystyle\sqrt{\frac{1}{t}}=0.1\ln({s})+1.$

(15)

The equation above is found by fitting $\sqrt{1/t}$ at the lowest perplexity against the scale extension by various factors $s$ using the "NTK-by-parts" method (Section 3.2) on LLaMA 7b, 13b, 33b and 65b models without fine-tuning. [...]
```

## Remarks

- The uneven scaling of the angles is the paper's "NTK-by-parts" interpolation, which Definition 1 states with the two thresholds left general; just after it the paper gives the values it found for the Llama family, $\alpha_{\mathrm{lo}} = 1$ and $\alpha_{\mathrm{hi}} = 32$, and states that they should be tuned on a case-by-case basis (Section 3.2). Position interpolation divides every position by the scale factor, so that the extended range falls inside the trained one (Appendix A.1, Eq. (16)), and the paper reports that it stops working beyond a factor of roughly $8$ even after fine-tuning (Section 3.1).
- The paper motivates the ramp by the wavelength: a dimension whose wavelength is longer than the trained context never completes a full rotation during training, so the paper presumes that its angle carries absolute position and that it should be interpolated, while a dimension whose wavelength is short carries relative position and should be left alone (Section 3.2). This is the paper's argument, not a theorem it proves.
- The temperature was fitted at the lowest perplexity of LLaMA 7B to 65B without fine-tuning, and the paper reports that the same values also apply fairly well to Llama 2 (Section 3.3). It describes the per-position perplexity change under the temperature in Appendix A.3.
- The paper also describes Dynamic Scaling, in which the scale factor is set at each forward pass to the ratio of the current sequence length to the trained length when that ratio exceeds one, rather than fixed for the whole run, and calls YaRN combined with it Dynamic-YaRN; it reports more than a doubling of the context window without fine-tuning (Sections 1 and 3.4).
- The paper indexes the rotary angles from one over the whole hidden dimension, `\theta_d = b^{-2d/|D|}` with `b = 10000`, writes the hidden dimension as `|D|`, the trained context length as `L`, the extended one as `L'` and the scale factor as `s`; this note writes the same angles over one attention head as $\omega_j = c^{-2j/d_{\text{head}}}$, as [[RoPE]] does, and calls the base $c$.
