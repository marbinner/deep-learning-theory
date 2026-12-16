---
type: result
summary: "On the Let It Wag! benchmark of 290 long-tailed concepts, all 40 tested CLIP models score below their own ImageNet accuracy, by 11.5 to 36.8 percentage points in the paper's own table."
rigor: empirical
provenance: published
source: "[[udandarao2024zero]]"
locator: "Section 6, Figure 6, Appendix O, Table 9"
assumes: ["[[LAION-400M]]"]
unreported: [initialization, objective, algorithm, regime]
shows: ["[[Concept frequency and performance]]"]
architectures: ["[[Convolutional networks]]", "[[Transformers]]"]
review: draft
---

On "Let It Wag!", a classification benchmark of 130K test images evenly spread over the 290 concepts the study curates as least frequent (Section 6 says "across all pretraining datasets", Appendix H.1 says "across LAION-400M ... out of the 4,029") — concepts like eggnog, wormsnake and tropical kingbird, whose curated set has a median pretraining frequency of 97.5 (Appendix H) — every one of the 40 tested CLIP models scores below its own ImageNet accuracy: the source reports drops of "upto 20% lower absolute accuracies compared to ImageNet" (Section 6), and the drops its Table 9 lists run from 11.53 to 36.80 percentage points, across model scales and the 10 pretraining distributions the source names. The fitted line against ImageNet has slope 1.58 for the higher-capacity models, which the source reads as a slowly closing gap.

## Method

The source curates the 290 concepts as the least frequent, removes those with zero counted frequency, downloads and hand-verifies the test images (Section 6 and Appendix H of the source), and evaluates 40 CLIP models with an ensemble of 80 prompts. The statistics of the curated 290 concepts are in Appendix H; its median pretraining frequency of 97.5 is over the set the test set was built from, before the concepts with zero counted frequency were removed — Appendix H lists Red-necked Grebe, SR-20 aircraft and Globe-flower, each with count 0, among the same 290. The finding is reported in a figure of the source plotting Let It Wag! accuracy against ImageNet accuracy for every model; the raw accuracies of all 40 models are in Appendix O, Table 9, and no single passage states the finding with its numbers.

## Remarks

- The benchmark measures performance on concepts the pretraining data barely contains; it does not separate the effect of frequency from the effect of the concepts being visually diverse or fine-grained.