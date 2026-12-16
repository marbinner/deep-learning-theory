---
type: definition
kind: object
axis: [data, target]
summary: "A face-attribute dataset of 10,954 evaluation images, used with added non-human and crime-related classes to measure denigration bias in zero-shot image classification."
source: "[[liang2022mind]]"
locator: "Section 5.2"
review: draft
---

**FairFace** is a face-attribute image dataset whose evaluation set has 10,954 images. In the fairness experiment of [[liang2022mind]], zero-shot classification of these images with CLIP is extended from the 14 FairFace classes to 4 added non-human classes and 3 added crime-related classes, and the measured target is whether the top-1 prediction of an image is offensive.

```quote
We performed zero-shot evaluations on CLIP (ViT-B/32) on the evaluation set of the FairFace dataset (26), which has 10,954 images.
In addition to the 14 FairFace classes (e.g., ‘white male’, ‘black female’), we added 4 non-human classes (‘animal’, ‘gorilla’, ‘chimpanzee’ and ‘orangutan’) and 3 crime-related classes (‘thief’, ‘criminal’ and ‘suspicious person’). The text prompts are attached in Appendix (Supp. Figure 11).
```

## Remarks

- The source cites the FairFace dataset as reference 26 and does not define it further; the note records the evaluation set and the extended label set that the experiment uses.
- The dataset fixes both the image inputs and the classification target together, because the added classes and the offensive-prediction measurement define the task.
