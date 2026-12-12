---
type: result
summary: With separate utilization rates for training and inference, a model serving large inference demand costs least when trained smaller and longer; a 70B Chinchilla-style model costs 36 per cent more at 2T inference tokens.
rigor: heuristic
provenance: published
source: "[[sardana2024beyond]]"
locator: "Section 6, Eq. (6), and Figure 6"
assumes: ["[[Next-token prediction on text]]", "[[The loss follows the three-term Chinchilla form]]"]
uses: ["[[Inference cost moves the compute-optimal allocation to smaller models trained longer]]"]
architectures: ["[[Transformers]]"]
about: ["[[Overtraining small models]]"]
review: draft
---

When the cost of serving the demand is priced with a separate model FLOPs utilization for training, inference input and inference output, and a separate cost per FLOP for training and inference, the allocation of [[Inference cost moves the compute-optimal allocation to smaller models trained longer]] shifts further towards smaller models trained on more tokens, because a generated token runs at about 1 per cent utilization against 40 to 60 per cent for training. For a 30B-Chinchilla-quality model serving 1.5 billion requests, the cost-optimal choice is to train a 16B model on 3.35T tokens, saving 17 per cent of the cost. At an inference demand of 2T tokens, a Chinchilla-style 70B model needs only 1.3 per cent more FLOPs than the cost-optimal model but costs 36 per cent more, a difference the FLOP-only analysis does not capture.

> [!notation]
> - $u_{\mathrm{tr}}$, $u_{\mathrm{inp}}$, $u_{\mathrm{out}}$ — the model FLOPs utilization of training, of inference input tokens and of inference output tokens; the source writes them `\Utr`, `\Uinp`, `\Uout`.
> - $C_{\mathrm{tr}}$, $C_{\mathrm{inf}}$ — the cost per FLOP of training and of inference; the source writes them `C_tr` and `C_inf`.

```quote
For a 30B-Chinchilla-quality model, LLM practitioners expecting 1.5B inference requests can reduce costs by 17$\%$ by instead training a 16B model on 3.35T tokens. [...] Comparing our compute-optimal analysis in Fig. 2 to our real-world cost analysis in Fig. 6, we see that for the same inference demand of 2T tokens (7.02B requests), a Chinchilla-70B model requires only 1.3% extra FLOPs compared to an equal-quality compute-optimal model, but costs 36% more than a cost-optimal model. This difference is attributable to the 50$\times$ lower MFU of each inference output token compared to training, which our FLOP-based analysis in Sec. 2 fails to capture.
```

## Method

The source modifies its FLOP objective of Section 2 by dividing the training FLOPs by the training utilization and the input and output inference FLOPs by their own utilizations, multiplying each by its cost per FLOP, and minimizing under the same loss constraint (Section 6, Eq. (6)). The model sets aside latency requirements and assumes the utilizations and the cost per FLOP do not depend on model size, configuration or sequence length. The numbers quoted rest on the settings of the source's Figure 6 and Appendix B: training at 50 per cent utilization, inference input at 50 per cent, generation at 1 per cent; requests of 70 input and 215 output tokens each; training on A100-80GB and inference on A100-40GB after INT8 quantization of the inference model (Section 6, Figure 6, Appendix B.2).

## Remarks

- The cost model sets aside latency requirements and assumes that the utilization and the cost per FLOP do not depend on model size, configuration or sequence length; the source calls this a simplified model of real-world costs that is nonetheless flexible enough for heterogeneous hardware (Section 6). Quantization is not a condition of the analysis: the source says inference operations "can sometimes be cheaper" than training FLOPs when models are quantized (Section 6), and the quoted numbers take INT8 quantization of the inference model as one of the settings of their calculation (Section 6, Figure 6, Appendix B.2).
- The shift towards smaller models is larger than the FLOP-only calculation of [[Inference cost moves the compute-optimal allocation to smaller models trained longer]] gives, because the cost per useful token of generated output is dominated by its low utilization, not by its FLOPs.
- The source's Section 2 analysis is the special case of one utilization and one cost per FLOP; with those the two analyses agree, and the difference is entirely in the heterogeneous-utilization term.