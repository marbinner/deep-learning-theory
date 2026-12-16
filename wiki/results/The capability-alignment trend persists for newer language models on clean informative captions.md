---
type: result
summary: For newer language models, alignment with DINOv3 correlates with MMLU and ARC accuracy on clean DOCCI captions but weakly on noisy WIT and CC3M captions.
rigor: empirical
provenance: published
source: "[[herbst2026where]]"
locator: "Section 3.2, Figures 3 and 4"
assumes: ["[[DOCCI image-caption pairs]]", "[[WIT image-caption pairs]]", "[[CC3M image-caption pairs]]"]
shows: ["[[Representational similarity]]"]
supports: ["[[The platonic representation hypothesis (conjecture)]]"]
architectures: ["[[Transformers]]"]
unreported: [objective, target, initialization, algorithm, regime]
about: ["[[Platonic representation hypothesis]]"]
review: draft
---

For newer language models, the alignment with DINOv3 on [[DOCCI image-caption pairs|DOCCI]] correlates with capability: Pearson correlation $r=0.66$ ($p=0.001$) with five-shot MMLU accuracy and $r=0.73$ ($p=0.0002$) with four-shot ARC Challenge accuracy at the maximally aligned layers, and both correlations remain significant after calibrated mutual $k$-NN. The trend persists on DOCCI captions compressed to $10\%$ of their length ($r=0.59$, $p=0.005$), while on the short noisy captions of [[WIT image-caption pairs|WIT]] and [[CC3M image-caption pairs|CC3M]] it is weak ($r=0.46$, $p=0.03$ on WIT; $r=0.26$, $p=0.25$ on CC3M). GSM8K accuracy does not correlate significantly with alignment, so cross-modal alignment is not a universal proxy for language-model capability but tracks capabilities that rely on semantic knowledge.

```quote
In contrast, DOCCI exhibits a stronger positive correlation when considering the maximally aligned layers ($r=0.66$, $p=0.001$), which remains significant with calibrated mutual $k$-NN ($r=0.66$, $p=0.001$). Importantly, this trend persists when DOCCI captions are compressed to 10% of their original length, with $r=0.59$ ($p=0.005$) for the maximally aligned layers. [...] Instead, the substantially weaker trend on the short and noisy WIT and CC3M captions, together with its persistence on original and summarized DOCCI captions, suggests that sufficiently clean and visually informative data is important for revealing shared structure between vision and language representations. [...] ARC performance correlates strongly with alignment at the maximally aligned layers (Pearson $r=0.73$, $p=0.0002$), and the correlation remains significant after calibration (Pearson $r=0.73$, $p=0.0002$).
```

> [!notation]
> - $r$ — the Pearson correlation coefficient between model capability and alignment.

## Method

The source evaluates 21 generative language models from the BLOOMZ, Llama, Mistral, Qwen, Gemma and DeepSeek families plus two text-embedding models, measuring mutual $k$-nearest-neighbour alignment with DINOv3 on image-caption pairs (1,024 pairs per dataset, $k=10$; WIT has one run, other datasets average five runs). Capability is five-shot MMLU accuracy for Figure 3, and four-shot ARC Challenge accuracy and five-shot GSM8K exact-match accuracy for Figure 4. The source compares WIT, CC3M, DOCCI and shortened DOCCI captions, and reports raw and calibrated mutual $k$-NN alignments at the maximally aligned layers.

## Remarks

- This is evidence for the capability-alignment trend of the [[The platonic representation hypothesis (conjecture)]] (`supports`), not a proof of convergence: the measurement is a correlation across models and does not establish that training toward capability causes alignment, and it is specific to capabilities involving semantic knowledge ([[herbst2026where]], Section 3.2).
- The source limits its empirical conclusions to the evaluated models, datasets and alignment metric, and notes that whether the findings generalize to modalities other than vision and language is open ([[herbst2026where]], Section 4).
- The training objectives, targets, initialization, algorithms and scale regimes of the model suite are not reported in a form that fixes conditions here, so those parts are listed as unreported.
