---
type: concept
summary: How the number of bits in which a model is trained and served enters the scaling of its loss with parameters and data, and what that says about how much precision to buy.
aliases: ["Precision-aware scaling laws"]
home: "[[Scale and emergence]]"
prerequisites: ["[[Neural scaling laws]]", "[[Quantization of neural networks]]"]
frameworks: []
models: []
architectures: ["[[Transformers]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> The bit precision of a language model acts on its loss like a smaller parameter count, and the loss that post-train quantization adds grows with the number of tokens the model saw, so past a critical data size more pretraining raises the loss of a model that will be quantized. The compute-optimal pretraining precision is about 7 or 8 bits and does not change with the compute budget, unless the model size is fixed, in which case it grows as the logarithm of the budget.

**Scaling laws for precision** relate the loss of a language model to three things at once: its number of parameters, the number of tokens it is trained on, and the number of bits in which its weights, activations and key-value cache are held. The first two are the subject of [[Neural scaling laws]]; precision is a third factor that decides both the quality and the cost of a model, since the compute of a run is taken to be linear in the precision, and since post-train quantization is the usual first attempt at cutting the memory a served model takes. The page records the precision-aware scaling laws of [[kumar2024scaling]], fitted on 465 OLMo-style transformer language models from 30 to 220 million parameters and from 1.5 to 26 billion tokens, trained in 3 to 16 bits and post-train quantized to several precisions. The laws are not theorems: they are parametric fits, and the source says its contribution is the functional forms and the trends, not the constants.

## Intuition

A model held to $P$ bits has fewer distinct values at its disposal, so each weight and each activation carries less information. The source's proposal is that this costs loss in the same way as removing parameters: a model of $p$ parameters trained at $P$ bits behaves like a model of $p_{\mathrm{eff}}$ parameters at high precision, where the factor falls from one towards zero as the precision falls and saturates as it rises. The factor is exponential in the precision rather than a power law, which is what makes the first few bits matter much more than the last few: the source finds the gains from added bits saturate at about 6 or 7 bits per weight. Precision and parameters are then two ways to buy the same thing, and the loss curves of the two trade off along contours of equal loss.

The second half of the picture is what happens after training. Post-train quantization takes the trained weights and rounds them to fewer bits, and the loss it costs is not the same at every scale. The source finds that it grows with the number of tokens the model was trained on and falls with its number of parameters, so that it is approximately a power law in the tokens per parameter. The source's intuition is that a model trained longer has compressed more into its weights, so that a perturbation of those weights costs more loss. Since the loss at the end of pretraining falls with more data while the degradation rises, the two effects cross: past a critical data size, more pretraining tokens raise the loss of the model that will be quantized. The source says that this size grows quickly with the precision, so at 8 bits it is far beyond any practical budget, while for models trained far past the compute-optimal token count it becomes relevant around 5 bits and dominant below.

Training in low precision and quantizing after training interact, and the interaction has two signs. A model trained at low precision is harder to degrade by quantization, because it has already adapted to noise of that size; but it has a smaller effective parameter count, which raises the degradation through the same power law in tokens per parameter. The source finds the first effect larger, so models trained in lower precision lose less when they are quantized, and it unifies the two regimes in one law.

## The smallest model that shows it

The source's smallest model is where the data effect is clearest, because it can be trained to the highest ratio of tokens to parameters within the compute budget. A model of 30 million parameters is trained on 1.5, 3, 6, 13 and 26 billion tokens of [[Dolma]], a ratio from about 50 to about 870 tokens per parameter, and each copy is quantized after training. The degradation grows with the number of tokens in the source's Figure 2, and at the lowest precisions the loss after quantization rises with the data over part of the range, so that adding tokens can make the model worse at inference. At the other model sizes the same pattern holds with a smaller degradation, which is the second half of the finding: larger models degrade less.

The precision side has an equally small demonstration. In the source's grid over the parameter count and the weight precision at a fixed 13 billion tokens, the IsoLoss contours run diagonally: a model with fewer parameters at a higher precision reaches the loss of a larger model at a lower precision. The trade is steep at 3 or 4 bits and flattens by 6 or 7, where the effective parameter count is close to the parameter count.

## Formal statement

The page needs two quantities before it can state the laws. The first is the [[Precision-effective parameter count]], the parameter count that a model behaves like at a given precision of each of its parts:

![[Precision-effective parameter count]]

The second is the [[Post-train quantization degradation]], the loss that quantizing a trained model adds:

![[Post-train quantization degradation]]

With the two defined, the degradation after training is a fitted law in the tokens per parameter and the quantized precision. Its consequence is the critical data size, past which more pretraining raises the loss of the quantized model:

![[Post-train quantization degradation grows with the token-to-parameter ratio]]

The other half is the effect of precision during training, which enters the loss through the effective parameter count:

![[Reduced weight precision lowers the loss as if the parameter count were smaller]]

The two laws are unified by a form in which the degradation is the product of an overtraining factor and a robustification factor, and in which the second is the larger:

![[Models trained in lower precision degrade less under post-train quantization]]

The last quantity is the [[Compute-optimal precision]], the precision that spends a fixed budget best when the parameter count and the tokens are chosen with it:

![[Compute-optimal precision]]

The laws are fitted, so what follows from them about how to spend a budget is a calculation and not a theorem. When the budget is spent on parameters, tokens and precision together, the precision drops out of the first-order conditions, and the compute-optimal precision is the same at every budget:

![[Compute-optimal pretraining precision is independent of the compute budget]]

When the model size is fixed and only the tokens and the precision are chosen, the precision re-enters, and the optimum grows as the logarithm of the budget:

![[With the model size fixed the compute-optimal precision grows logarithmically in compute]]

## Evidence and limits

The evidence is a single suite of runs, and the fits are good ones. The degradation law of the first result has $R^2 = 0.97$ over its fitted points, and the unified law has $R^2 = 0.90$ over more than 1000 points, the 465 runs each quantized to several precisions. The source checks the trend of the degradation with two other post-train quantizers, AWQ and round-to-nearest, and with a linear learning-rate schedule on its smallest model, and it checks the precision trend under a second set of hyperparameters on a different corpus, [[C4]], at a smaller scale (Appendices F, G and A). The compute-optimal precision is checked against floating-point runs from 4 to 32 bits and from 220 million to 1.6 billion parameters, where the observed optimum is close to the predicted one (Section 4.3.2, Figure 6).

The limits are the source's own, and they are substantial. One architecture is used throughout, a standard Transformer++ on the common-crawl split of Dolma, precisely so that the architecture is held fixed while the effects of precision, parameters and tokens are compared in a controlled way; the source says that low-precision training in practice comes with architectural changes that close part of the gap to full precision (Section 6). The compute saving is assumed linear in the precision, while the source says the real saving from halving the precision is less than a factor of two because of systems overhead. Only the loss is measured, with no downstream evaluation of any model. The fits are on integer quantization of the forward pass, with simulated quantization on H100 GPUs, and the floating-point case is treated only in a preliminary way, with the separate roles of mantissa and exponent bits left to future work (Appendices D and N). The fitted constants are not expected to transfer: the source says they depend on the architecture and the dataset, and that its contribution is the functional forms (Section 2.2, Appendix K).

Two further limits are in the statements themselves. The critical data size is a consequence of two fitted curves, and its value depends on constants that the source does not expect to hold elsewhere. And the result that lower training precision lowers the degradation is about the degradation and not about the model: a model trained at lower precision still has a higher loss before quantization, because its effective parameter count is smaller.

## Relation to other ideas

The laws extend [[Neural scaling laws]] by a third axis, and they use the form of [[hoffmann2022training]] with one substitution: the parameter count becomes the precision-effective one. A similar move is made by [[Routed and dense language models scale alike in an effective parameter count with a cutoff|Clark et al. 2022]] for routed models, where an effective parameter count makes routed and dense models fall on one line; the two counts are different quantities, one for the number of experts and one for the number of bits.

The page is the scaling-law counterpart of two pages on the mechanics. [[Low-precision training]] records what it takes to run training in half precision at all, the loss scaling and the single-precision master copy of the weights; the laws here ask what that precision costs in loss. [[Quantization of neural networks]] records the error that rounding introduces and the settings in which accuracy survives it; the laws here say how that error grows with data and shrinks with parameters. [[Post-training quantization]] and quantized training — [[Quantization-aware training]] of the weights, and [[Low-precision training]] of the weights, the activations and the attention — are the procedures the source compares, and its robustification effect is the source's account of why a model trained in low precision is less harmed by quantization.

What the page does not cover is as much a part of it. The laws are about loss, and the source measures no downstream task; they are fitted on one architecture and one corpus; and the precision of the optimizer state and of the backward pass are outside them, while the floating-point formats are treated only in a preliminary way. The source says that whether its predicted optimum survives at larger scale is untested, and that its trends are suggestive rather than prescriptive.
