---
type: definition
kind: object
family: dataset
summary: A Common Crawl image-text dataset with alt-text captions, the pretraining dataset of the 24 text-to-image models of [[udandarao2024zero]]'s concept-frequency analysis.
axis: data
source: "[[udandarao2024zero]]"
locator: "Sections 3.1.2 and 3.1.1"
modality: [image, text]
synthetic: no
review: draft
---

**LAION-Aesthetics** is the Common Crawl image-text dataset [[udandarao2024zero]] use as the pretraining dataset of its 24 text-to-image models: the source describes it as containing "raw images downloaded from Common-Crawl with alt-texts as the captions, which can be inherently very noisy as they are uploaded by non-expert humans as a placeholder for images" (Section 3.1.1), and states that its T2I pretraining dataset is LAION-Aesthetics (Section 3.1.2, "Datasets"). The dataset is a subset of [[LAION-5B]], which [[udandarao2024zero]] cites as [111]; the source gives no size or filter threshold for it.

```quote
Finally, LAION-400M [110] and LAION-Aesthetics [111] contain raw images downloaded from Common-Crawl [101] with alt-texts as the captions, which can be inherently very noisy as they are uploaded by non-expert humans as a placeholder for images.
```

## Remarks

- The source gives no size for LAION-Aesthetics; `examples` is left out for that reason.
- The source names the aesthetics-filtered subset of LAION-5B used for the T2I models (Section 3.1.2, "Our pretraining dataset is LAION-Aesthetics [111]"); it gives no threshold for the filter, and the definition states none.