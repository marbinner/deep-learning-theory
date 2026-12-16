---
type: result
summary: "At CLIP's learned temperature 1/100, the observed modality gap is a global minimum of its contrastive loss on 5,000 MSCOCO Caption pairs, and higher temperatures weaken the repulsion and shrink the gap in fine-tuning."
rigor: empirical
provenance: published
source: "[[liang2022mind]]"
locator: "Section 4.2 and Figure 3"
assumes: ["[[MSCOCO]]", "[[Image-text contrastive loss]]"]
shows: ["[[Modality gap]]"]
unreported: [architecture, initialization, algorithm, regime]
review: draft
---

On 5,000 image-caption pairs from the validation set of [[MSCOCO|MSCOCO Caption]], the [[Image-text contrastive loss]] of CLIP is smallest at the model's observed modality gap, whose Euclidean distance between the mean image embedding and the mean text embedding is $\lVert\Delta_{\mathrm{gap}}\rVert = 0.82$, when the temperature is CLIP's learned value $\tau = 1/100$. Shifting all image embeddings and text embeddings toward closing the gap raises the loss, and shifting the text embeddings to the opposite side produces a local minimum; the source reads this as a repulsive structure of the loss landscape that preserves the gap. As the temperature increases, the repulsive structure and the local minimum disappear and closing the gap becomes more optimal. Fine-tuning CLIP on the MSCOCO Caption training set at six temperatures from $1/100$ to $1$ decreases the gap distance monotonically with temperature, with the high temperatures $1/10$ and $1$ reducing or closing the gap while the low temperatures do not.

```quote
Figure 3(b) shows the contrastive loss landscape on different amount of modality gap under temperature $\tau=\frac{1}{100}$ (i.e., CLIP’s learned final temperature). We found that the default gap distance $\|\vec{\Delta}_{\text{gap}}\|=0.82$ actually achieves the global minimum, and shifting toward closing the gap increases the contrastive loss.
Interestingly, there is a local minimum when we shift the text embeddings to the opposite side in a “back-to-back position.”
Together, these results show that there is a repulsive structure in the contrastive loss landscape that preserves the modality gap. However, when the temperature increases (Figure 3(c,d)), the repulsive structure and the local minimum gradually disappear, and closing the gap becomes more optimal. This indicates that the repulsive structure and the optimal gap are temperature-dependent.
[...]
To further investigate the impact of temperature on modality gap, we fine-tune CLIP under 6 different temperatures
$\tau\in\{\frac{1}{100},\frac{1}{50},\frac{1}{30},\frac{1}{20},\frac{1}{10},1\}$
respectively, on MSCOCO Caption training set with batch size 64.
We found that a high temperature ($\tau\in\{\frac{1}{10},1\}$) in fine-tuning significantly reduces or closes the gap, while a low temperature does not. The gap distance $\|\vec{\Delta}_{\text{gap}}\|$ decreases monotonically with increasing temperature (Supp. Figure 8).
```

> [!notation]
> - $\Delta_{\mathrm{gap}}$ — the modality gap vector: the difference between the mean of the image embeddings and the mean of the text embeddings of the 5,000 pairs.
> - $\tau$ — the temperature of the image-text contrastive loss.

## Method

The source embeds 5,000 MSCOCO Caption validation pairs with CLIP (evaluated with batch size 50), defines the modality gap as the difference between the mean of the $\ell_2$-normalized image embeddings and the mean of the $\ell_2$-normalized text embeddings, then shifts every image embedding and text embedding toward closing the gap by an amount that varies across the experiment and renormalizes each embedding to the unit sphere. It recomputes the remaining gap distance and the contrastive loss at each shift and at several temperatures (Figure 3). For the fine-tuning experiment, it trains CLIP on the MSCOCO Caption training set with batch size 64 at the six listed temperatures and measures the gap distance on the validation pairs (Section 4.2, Supplementary Figure 8).

## Remarks

- The source reports that the repulsive structure also appears in a six-pair simulation on a 3D sphere when two of the pairs are mismatched, and disappears when the mismatch is removed; it says real data misalignment is common but how far it shapes the gap is left to future work (Section 4.3).
- The experiment shifts pretrained embeddings rather than retraining the encoders, and the source does not name the CLIP variant used for the loss-landscape probe (Section 4.2).
- The source notes that the objective's low temperature encourages the gap while a separate model trained from scratch with the gap removed at initialization still develops a gap of 57% the size of the unamended model (Section 4.4).
