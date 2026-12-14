---
type: result
summary: For Transformers pretrained on natural language or on a text-and-code mix and fine-tuned on Python, the effective data transferred is a power law in the number of parameters and the fine-tuning set over four and three orders of magnitude.
rigor: empirical
provenance: published
source: "[[hernandez2021scaling]]"
locator: "Eq. (1.1) and Table 1"
assumes: ["[[Pre-training on natural language and fine-tuning on Python code]]", "[[Token-level cross-entropy on Python code]]", "[[Low-data regime of fine-tuning]]", "[[Initialization from a pretrained language model]]", "[[Cross-entropy of the next token]]", "[[Adam]]"]
shows: ["[[Power-law scaling of the effective data transferred]]"]
quantity: ["[[Effective data transferred]]"]
architectures: ["[[Transformers]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

In the [[Low-data regime of fine-tuning|low-data regime]], the [[Effective data transferred|effective data transferred]] to Python is a [[Power-law scaling of the effective data transferred|power law]] in the number of parameters and in the size $D_{\mathrm{F}}$ of the fine-tuning set,

$$D_{\mathrm{T}} = c_{\mathrm{T}}\, N^{\beta}\, D_{\mathrm{F}}^{\alpha}.$$

For transfer from natural language to Python the fitted coefficients are $c_{\mathrm{T}} = 1.9 \times 10^{4}$, $\alpha = 0.18$ and $\beta = 0.38$; for transfer from an equal mix of natural language and non-Python code they are $c_{\mathrm{T}} = 2.1 \times 10^{5}$, $\alpha = 0.096$ and $\beta = 0.38$. The fit covers over four orders of magnitude in the number of parameters and three in the size of the fine-tuning set. Because $\beta \approx 2\alpha$ for transfer from text, a tenfold increase in the number of parameters is worth about a hundredfold increase in fine-tuning data under these conditions.

> [!notation]
> - $N$ — the number of non-embedding parameters: the number of model parameters excluding the vocabulary and positional embeddings.

```quote
We use $D_{T}$ to represent the effective data transferred, i.e. the amount of additional python data that a model of the same size trained on only python would have needed to achieve the same loss on python as a model pre-trained on language. [...] The scaling law for transfer in equation 1.1 is at the core of many key insights and predictions in this work. We find the simplicity of this result very intriguing: $$\boxed{D_{T}=\textrm{effective data transferred}=k(D_{F})^{\alpha}(N)^{\beta}}$$ (1.1) where $N$ is the number of non-embedding model parameters, and $D_{F}$ is the size of the fine-tuning data distribution.
```

## Method

The models are Transformers whose number of non-embedding parameters spans four orders of magnitude, pretrained on a corpus of natural language or on an equal mix of natural language and non-Python code, then fine-tuned on a corpus of Python code with 3% of it held out for evaluation. All runs were trained to convergence at the optimal early-stopping point with [[Adam]], a batch size of 256, sequences of 2048 tokens, a warm-up of 3000 steps and a vocabulary of 50257 tokens. The effective data transferred was obtained by comparing each fine-tuned model with from-scratch runs of the same size (Figure 1), and the law was fitted by first fitting the fraction of effective data that comes from transfer and then the global law (Appendix C); the coefficients are those of Table 1.

## Remarks

- The paper writes the prefactor as `k` and the number of parameters as `N`; this note writes $c_{\mathrm{T}}$ and keeps $N$, the number of non-embedding parameters, because the wiki uses $k$ for an index and $p$ for the number of trainable parameters, which here would count the embeddings the source leaves out.
- The paper says that the exponent $\beta$ appears to depend only on the model architecture and the target distribution, and that it measures how the architecture generalizes on that distribution; it says that $\alpha$ measures the directed proximity of the two distributions. Both readings are hypotheses of the paper, not consequences of the fit.
- The fit is to the low-data regime only. For the text-and-code mixture the paper reports that the fit no longer holds in the medium-data regime (Appendix D), and it says that the interpolation is poorly conditioned there.
- The paper does not fit a closed form to the from-scratch Python runs, so the law is a fit to the effective data and not to the loss itself (Appendix E).
