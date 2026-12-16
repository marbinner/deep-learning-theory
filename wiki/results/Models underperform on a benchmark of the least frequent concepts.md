---
type: result
summary: "On the Let It Wag! benchmark of 290 long-tailed concepts, all 40 tested CLIP models score below their own ImageNet accuracy, by 11.5 to 36.8 percentage points computed from the paper's own table."
rigor: empirical
provenance: published
source: "[[udandarao2024zero]]"
locator: "Section 6, Figure 6, Appendix O, Table 9"
assumes: ["[[Conceptual Captions]]", "[[CC-12M]]", "[[YFCC-15M]]", "[[OpenAI-WIT]]", "[[WebLI]]", "[[DataComp]]", "[[DataComp-DFN]]", "[[CommonPool]]", "[[LAION-400M]]", "[[LAION-2B]]", "[[MetaCLIP-400M]]", "[[MetaCLIP-FullCC]]", "[[SynthCI-30M]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Concept frequency and performance]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

On "Let It Wag!", a classification benchmark of 130K test images evenly spread over the 290 concepts the study curates as least frequent (Section 6 says "across all pretraining datasets", Appendix H.1 says "across LAION-400M ... out of the 4,029") — concepts like eggnog, wormsnake and tropical kingbird, whose curated set has a median pretraining frequency of 97.5 (Appendix H) — every one of the 40 tested CLIP models scores below its own ImageNet accuracy: the source reports drops of "upto 20% lower absolute accuracies compared to ImageNet" (Section 6), and the drops computed from the accuracies its Table 9 lists run from 11.53 to 36.80 percentage points, across model scales and 10 different pretraining data distributions (Section 6). The fitted line against ImageNet has slope 1.58 for the higher-capacity models, which the source reads as the gap seeming to close.

```quote
For classification, we evaluate 40 text-image (CLIP) models on the “Let It Wag!” classification dataset, using an ensemble of 80 prompts from Radford et al. [98].
[...]
Text-Image Classification Results. We showcase the results of our long-tailed classification task in Fig. 6—we plot results of all models on both “Let It Wag!” (y-axis) and ImageNet (x-axis). We observe that all models underperform by large margins on the long-tailed “Let It Wag!” dataset (upto 20% lower absolute accuracies compared to ImageNet). This performance drop-off generalises across all model scales and 10 different pretraining data distributions, reinforcing the notion that all web-sourced pretraining datasets are inherently constrained to be long-tailed. With that said, note that the higher capacity models (fitted line with slope=1.58 in Fig. 6) seem to be closing the gap to ImageNet performance, indicating improved performance on the long-tailed concepts.
```

## Method

The source curates the 290 concepts as the least frequent, removes those with zero counted frequency, downloads and hand-verifies the test images (Section 6 and Appendix H of the source), and evaluates 40 CLIP models trained on the 13 pretraining datasets of Table 9 with an ensemble of 80 prompts. The statistics of the curated 290 concepts are in Appendix H: its median pretraining frequency is 97.5, and it lists Red-necked Grebe, SR-20 aircraft and Globe-flower, each with count 0, among the same 290, although Appendix H.1 says concepts with zero counts were removed. The finding is reported in Section 6 and plotted in Figure 6, which plots Let It Wag! accuracy against ImageNet accuracy for every model; the raw accuracies of all 40 models are in Appendix O, Table 9, from which the drops of 11.53 to 36.80 percentage points are computed.
