---
type: result
summary: "Fine-tuning a pretrained CLIP on MSCOCO Caption at six temperatures from 1/100 to 1 decreases the modality gap distance monotonically with temperature, and only high temperatures close or reduce it."
rigor: empirical
provenance: published
source: "[[liang2022mind]]"
locator: "Section 4.2 and Supplementary Figure 8"
assumes: ["[[MSCOCO]]", "[[Two-encoder multimodal model]]", "[[Symmetric contrastive loss over paired modalities]]", "[[Initialization from pretrained weights]]"]
unreported: [algorithm, regime]
uses: ["[[Modality gap (definition)]]"]
shows: ["[[Modality gap]]"]
review: draft
architectures: ["[[Transformers]]"]
---

Fine-tuning a pretrained [[Two-encoder multimodal model|two-encoder multimodal model]] (CLIP) on the [[MSCOCO|MSCOCO Caption]] training set with the [[Symmetric contrastive loss over paired modalities|symmetric contrastive loss]] at batch size 64 and six temperatures $\tau \in \{1/100, 1/50, 1/30, 1/20, 1/10, 1\}$ gives a [[Modality gap (definition)|modality gap]] whose distance decreases monotonically as the temperature increases, evaluated on the MSCOCO Caption validation set. The source reports that high temperatures ($\tau \in \{1/10, 1\}$) significantly reduce or close the gap while low temperatures do not.

```quote
To further investigate the impact of temperature on modality gap, we fine-tune CLIP under 6 different temperatures
$\tau\in\{\frac{1}{100},\frac{1}{50},\frac{1}{30},\frac{1}{20},\frac{1}{10},1\}$
respectively, on MSCOCO Caption training set with batch size 64.
We found that a high temperature ($\tau\in\{\frac{1}{10},1\}$) in fine-tuning significantly reduces or closes the gap, while a low temperature does not. The gap distance $\|\vec{\Delta}_{\text{gap}}\|$ decreases monotonically with increasing temperature (Supp. Figure 8).
```

## Method

A pretrained CLIP model is fine-tuned on the training set of MSCOCO Caption at each of the six temperatures with batch size 64, and the gap distance is evaluated on the validation set of MSCOCO Caption (Section 4.2 and Supplementary Figure 8). The source does not state the number of fine-tuning steps or the optimizer, and reports the result as the curve of gap distance against temperature in Supplementary Figure 8.

## Remarks

- The statement reports the monotonic dependence on the fine-tuning temperature; it does not give a numerical gap distance for each temperature in the text.
- The learning rate, optimizer, number of epochs and other details of the fine-tuning run are not reported in the main text or in the caption of Supplementary Figure 8.
- The fine-tuning experiment is separate from the embedding-shift experiment on frozen CLIP embeddings, which evaluates the contrastive loss at shifted embeddings rather than training.
