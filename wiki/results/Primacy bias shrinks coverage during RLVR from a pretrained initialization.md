---
type: result
summary: "In a controlled MNIST experiment with Zipf-skewed pretraining, RLVR fine-tuning from a pretrained model shrinks coverage while training from random initialization does not."
rigor: empirical
provenance: published
source: "[[nguyen2026primacy]]"
locator: "Section 4.1, Figures 1–2"
assumes: ["[[MNIST]]", "[[Group relative policy optimization]]", "[[Correctness reward from a deterministic verifier]]", "[[Pretraining on Zipf-skewed MNIST]]", "[[Pass-fail problems]]"]
unreported: [architecture, regime]
about: ["[[Diversity under reward optimization]]"]
review: draft
---

In a controlled MNIST image-classification experiment, a neural network is pretrained on labelled digits with class frequencies following Zipf's law and then fine-tuned by [[Group relative policy optimization|GRPO]] with reward 1 for a correct predicted class and 0 otherwise (Section 4.1). With pretraining skew parameter 1.2, RLVR training from the pretrained model leads to coverage shrinkage on test inputs under the easy and uniform fine-tuning distributions, whereas RLVR training from a randomly initialized model does not; on hard examples Pass@$k$ initially improves and then declines with prolonged training. Fine-tuning from the pretrained model on easy examples sharpens already learned classes and shrinks coverage, and the decline on hard examples accompanies increasing loss on easy classes as easier examples are forgotten (Section 4.1, Figures 2–3).

```quote
To study the role of data distribution in RLVR, we also construct three fine-tuning datasets: $\mathcal{D}_{\text{easy}}$, $\mathcal{D}_{\text{hard}}$, and $\mathcal{D}_{\text{uniform}}$, corresponding to data distributions that emphasize dominant classes, rare classes, and a uniform distribution over all classes, as shown in Figure 1 (right).
Our first observation is that RLVR training from a pre-trained model (using $\beta=1.2$) leads to coverage shrinkage, whereas RLVR training from a randomly initialized model does not (as shown in Figure 2, left). Notably, this observation holds across different finetuning datasets.
Secondly, when fine-tuning from a pre-trained model, using easy problems leads to a shrinkage in coverage, where the model primarily sharpens its performance on already well-learned classes, similar to observations in post-trained LLMs [41]. On the other hand, training on hard problems can initially improve Pass@$k$ but eventually degrades with prolonged training. As shown in Fig. 2 (right), the loss on easy classes steadily increases over the course of training. This indicates that focusing on difficult examples induces forgetting of easier ones, ultimately leading to a decline in Pass@$k$.
```

## Method

The experiment is a supervised image-classification pretraining on MNIST followed by GRPO fine-tuning where reward is 1 for the correct class and 0 otherwise. The class frequency of pretraining data follows Zipf's law, so that rarer classes are less frequent; the source uses skewness parameter 1.2 and constructs three fine-tuning datasets emphasizing dominant classes, rare classes, or uniform classes (Sections 4.1). It trains identical network variants from the pretrained initialization and from random initialization, and measures Pass@$k$ coverage on test inputs over training, plus centered kernel alignment between the initial neural tangent kernel and target labels and the fraction of parameters changing during RL (Sections 4.1–4.2, Figures 2–3).

## Remarks

- The source reports that larger pretraining skew delays improvements on hard problems, yields sparser parameter updates, and lowers CKA alignment on hard data (Sections 4.1–4.2, Figure 3).
- The source's LLM experiments further report that RLVR-fine-tuned reasoning models are well approximated by linearization around the base model with small feature and kernel drift, which it interprets as a lazy regime (Section 5).
- The architecture of the toy classifier and the full optimizer settings are not stated in the paper.
