---
type: definition
kind: object
family: positional-encoding
summary: "NTK-aware scaling extends the context window of a rotary model by raising its rotary base to a power of the extension ratio, so that low-frequency dimensions are interpolated and high-frequency ones are not scaled at all."
axis: architecture
source: "[[peng2023yarn]]"
locator: "Section 3.1; Appendix A.2, Definition 3, Eqs. (17)–(22)"
scheme: rotary
learned: no
applied-to: queries-and-keys
variant-of: "[[RoPE]]"
about: ["[[Positional encoding]]"]
review: draft
---

Let a model with the [[RoPE|rotary position embedding]] be pretrained on sequences of length at most $n_{\text{train}}$ tokens, and let the window be extended to $n_{\text{new}}$ tokens, so that the extension ratio is $\rho = n_{\text{new}}/n_{\text{train}}$. **NTK-aware scaling** changes the [[RoPE|rotary base]] $c$ of the model rather than the positions: it raises the base to the power of the ratio of the head dimension to the head dimension less two,

$$c' = c\, \rho^{\,d_{\text{head}}/(d_{\text{head}}-2)},$$

and then applies the [[RoPE|rotary position embedding]] with the new base $c'$ at the original positions $\mathrm{pos} \in [0, n_{\text{new}})$. The angle of dimension $j$ is then $\omega_j' = (c')^{-2j/d_{\text{head}}}$, so the lowest frequency dimension, whose angle is $c'^{-2/d_{\text{head}}}$, is scaled to match position interpolation, while the highest frequency dimension is left almost unchanged: the interpolation pressure is spread across the dimensions instead of being applied to all of them equally, as [[Position interpolation]] does. The change introduces no trainable parameter; the source states that the best base usually has to be found empirically rather than read off the extension ratio.

> [!notation]
> - $c$ — the rotary base the model was pretrained with, $10000$ in the original form; the source writes it `b`. The base after NTK-aware scaling is $c'$, the source's `b'`.
> - $\rho$ — the extension ratio: the length of the extended window divided by the length the model was trained on; the source writes it `s`, as $L'/L$.
> - $d_{\text{head}}$ — the dimension of one attention head, the `|D|` of the source's angles; the source indexes the angles over the whole hidden dimension.
> - $\mathrm{pos}$ — the position of a token in the sequence, from $0$ onwards.
> - $n_{\text{train}}$ — the context window the model was pretrained at, in tokens; the source writes `L`.
> - $n_{\text{new}}$ — the extended context window, in tokens; the source writes `L'`.

```quote
As an alternative, (bloc97, 2023b) proposed the "NTK-aware" interpolation by taking the loss of high frequency into account. [...] In order to alleviate this issue, the "NTK-aware" interpolation was developed in (bloc97, 2023b). Instead of scaling every dimension of RoPE equally by a factor $s$, we spread out the interpolation pressure across multiple dimensions by scaling high frequencies less and low frequencies more. [...] However, one major disadvantage of this method is that given it is not just an interpolation scheme, some dimensions are slightly extrapolated to "out-of-bound" values, thus fine-tuning with "NTK-aware" interpolation [bloc97, 2023b] yields inferior results to PI [Chen et al., 2023].
```

## Remarks

- The method was published by bloc97 in a Reddit post of 29 June 2023, "NTK-Aware Scaled RoPE allows LLaMA models to have extended (8k+) context size without any fine-tuning and minimal perplexity degradation" (https://www.reddit.com/r/LocalLLaMA/comments/14lz7j5/), which the source cites as `(bloc97, 2023b)` and calls, with the two improvements that followed it, one of the "previous unpublished works" (Section 1). The post itself does not give the formula for the base; it links a Colab notebook with the code and says the author "might give a more detailed explanation on how I derived the formula used to calculate the base" (closing remark). The source gives the formula in Appendix A.2, Definition 3, Eqs. (17)–(22), and derives it there from the requirement that the lowest frequency be scaled as much as linear positional scaling and the highest frequency stay constant (Eq. (21), solved for $b'$ in Eq. (22)).
- The source states that the method "performs much better at extending the context size of non-fine-tuned models compared to PI" (Appendix A.2), and that because it is "not just an interpolation scheme", some dimensions are slightly extrapolated to "out-of-bound" values, so that fine-tuning with it yields inferior results to position interpolation; the theoretical scale factor does not accurately describe the true context extension scale, and the scale value has to be set higher than the expected scale for a given context length extension (Appendix A.2). Section 3.1 adds that the best base "usually has to be found empirically", which increases the cost of obtaining a successful fine-tuned model.
- Code Llama (Rozière et al., 2023) adopts the method under the name RoPE "adjusted base frequency" (ABF), "by manually scaling the base $b$ to 1M", shortly before the source was released (Section 3.1). The source also notes that "Dynamic NTK" (emozilla, 2023) and "NTK-by-parts" (bloc97, 2023a) are improvements of it with different emphasis (Section 1); those are separate entries.
- The source writes the angles over the whole hidden dimension, `\theta_d = b^{-2d/|D|}` with `b = 10000`, the base after the change as `b'`, the scale factor as `s` and the hidden dimension as `|D|`; this note writes the angles of one attention head as in [[RoPE]], with $d_{\text{head}}$ and the base $c$, and calls the extension ratio $\rho$ as [[Position interpolation]] and [[YaRN]] do.
- The post itself reports measurements that the source does not repeat: on LLaMA 7B, on a subset of the gov_report splits of the tau/scrolls dataset and without fine-tuning, a factor `alpha` of 8 gives the same context size increase as the scale 4 of SuperHOT with much less perplexity degradation (graphs of average perplexity on 40 very long prompts of 12k+ context size); the author states that the formula was derived "during lunch" and that fine-tuning performance was not tested. These are the post's own claims, at the address above, and no paper in this wiki verifies them.