---
type: definition
kind: procedure
summary: "Classifying an image without task labels by choosing the class whose text embedding has the largest temperature-scaled cosine similarity to the image embedding under softmax."
source: "[[radford2021learning]]"
locator: "Section 3.1.2"
review: draft
---

A **zero-shot image classifier from image-text similarity** is a classifier built from the trained encoders of an image-text contrastive model and the names of a dataset's classes. For an input image and the names of the $M$ candidate classes, the procedure is:

1. encode the image to an $\ell_2$-normalized embedding $u$ and each class name, or a prompt containing it, to an $\ell_2$-normalized text embedding $v_k$;
2. compute the logits $u^\top v_k / \tau$, where $\tau$ is the temperature of the model;
3. normalize the logits into a probability distribution over the $M$ classes with a softmax, and predict the class with the largest probability.

The text embeddings can be computed once and reused for every image of the dataset. The resulting predictor is a multinomial logistic regression with $\ell_2$-normalized inputs and $\ell_2$-normalized weights, no bias, and temperature scaling.

> [!notation]
> - $u$ — the $\ell_2$-normalized embedding of the image to be classified.
> - $v_k$ — the $\ell_2$-normalized embedding of a text prompt for candidate class $k$.
> - $M$ — the number of candidate classes.
> - $\tau$ — the temperature of the image-text contrastive model, which scales the cosine similarities.

```quote
CLIP is pre-trained to predict if an image and a text snippet are paired together in its dataset. To perform zero-shot classification, we reuse this capability. For each dataset, we use the names of all the classes in the dataset as the set of potential text pairings and predict the most probable (image, text) pair according to CLIP. In a bit more detail, we first compute the feature embedding of the image and the feature embedding of the set of possible texts by their respective encoders. The cosine similarity of these embeddings is then calculated, scaled by a temperature parameter $\tau$, and normalized into a probability distribution via a softmax. Note that this prediction layer is a multinomial logistic regression classifier with L2-normalized inputs, L2-normalized weights, no bias, and temperature scaling.
```

## Remarks

- The source also expands each class name with prompt templates such as "A photo of a {label}." and ensembles the text embeddings of several prompts, which improves zero-shot ImageNet accuracy by almost 5 points over the contextless class name (Section 3.1.4).
- The same text encoder thus acts as a hypernetwork that generates the weights of a linear classifier from words; the source calls the image encoder the computer vision backbone and the text encoder the generator of the classifier's weights (Section 3.1.2).
- The procedure assumes the class names are available as short texts; the source notes that most datasets annotate images only with numeric label ids and a separate mapping to English names, that some datasets lack the mapping altogether, and that labels may be chosen haphazardly without anticipating zero-shot transfer (Section 3.1.4). It discusses the broader impacts of user-defined classes in Section 7.
