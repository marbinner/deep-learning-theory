---
type: result
summary: "On a network trained where two concepts always appear together, the vector of one has a misleadingly high TCAV score for a class whose label depends on neither, and its similarity to the other's vector grows with their association."
rigor: empirical
provenance: published
source: "[[nicolson2024explaining]]"
locator: "Section 6.2, Figure 4 and Figure 5(a)"
assumes: ["[[Concept activation vector]]", "[[Activation steering]]", "[[Binary classification task]]"]
unreported: [initialization, objective, data]
shows: ["[[Interpretability illusions]]"]
architectures: ["[[Convolutional networks]]"]
about: ["[[Concept activation vectors]]", "[[Probing]]"]
review: draft
---

A [[Concept activation vector|concept vector]] is found from a concept's own examples, and nothing in its construction says that the examples show only that concept. On three versions of a synthetic dataset that differ only in how strongly two concepts are associated, a convolutional network trained on them gives vectors whose pairwise cosine similarities track that association, and on the version where the two concepts only ever co-occur the similarity of their two vectors approaches the similarity of a vector with itself. The consequence for the explanation is measured on the class "striped triangles", whose label depends on stripes and shape alone: on the version with no association only the stripe and triangle vectors score high, while on the version where the only shape that is red is a triangle the model appears sensitive to a third concept as well, red, although 2,374 of the 5,000 test images of that class are striped triangles and none is misclassified, so the paper reads it as unlikely that the model uses the red concept for its prediction. The paper's reading is that the association between the vectors, and not the model's use of the red concept, produces the high score for the red concept.

```quote
Next, we investigate the effect of entangled concept vectors on TCAV scores. We analyse the TCAV scores for the 'striped triangles' class in $\mathbb{E}_{1}$ and $\mathbb{E}_{2}$. The class label depends solely on the presence stripes and triangle. Therefore, we expect all other concepts to obtain low TCAV scores (indicating negative sensitivity), as their presence makes the class less likely, or insignificant TCAV scores, if the concept is uninformative. [...] For $\mathbb{E}_{2}$ (the altered dataset), however, the model appears to be sensitive to red, triangle and stripes, with high TCAV scores for each. [...] $2,374/5,000$ images in the test dataset contain striped triangles. None of these are incorrectly classified, so it is unlikely that the model uses the red concept for its prediction. Instead, the association between CAVs causes a misleadingly high TCAV score for the red concept.
```

## Method

Three versions of the Elements dataset are used, identical apart from the association of the red and triangle concepts: every combination of colour, shape and texture equally likely; the only shape that is red is a triangle; and red and triangle only ever co-occurring ([[nicolson2024explaining]], Section 6.2). Vectors are found by the standard procedure of [[Concept activation vector]], thirty per concept with different negative sets, and entanglement is measured as the mean pairwise cosine similarity between the vectors of two concepts. The TCAV scores of the class of striped triangles are computed for every concept in each dataset version, with significance against vectors of random probe datasets as in Section 10.1.

## Remarks

The paper reads the negative cosine similarities of mutually exclusive concepts the same way: where an input carries at most one colour, the red vector encodes not-blue and not-green as well as red, so it "does not solely signify red" (Section 6.2). The finding is a property of the vectors and of the probe datasets, measured on synthetic images; the paper measures the same kind of vector association on a selection of ImageNet classes in its Appendix 13 (cosine similarities, not TCAV scores for one class); it says that a high score is not evidence that the model uses the concept, and the paper's own test is the accuracy of the class predictions on the images in question. Which concept a vector stands for is therefore a question about the probe dataset as much as about the network.