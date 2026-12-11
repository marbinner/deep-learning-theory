---
type: definition
kind: object
family: dataset
summary: "A synthetic visual-question-answering dataset of 100,000 rendered images of simple 3D objects and 999,968 automatically generated questions about them, each question a program that can be executed on the image's scene graph."
axis: [data, target]
source: "[[johnson2017clevr]]"
locator: "Section 3 and Figure 3"
modality: [image, text]
task: the answer to a natural-language question about the objects in an image, such as their attributes, counts, comparisons, existence, and spatial or same-attribute relations
examples: 100000
synthetic: yes
review: draft
---

**CLEVR**, the Compositional Language and Elementary Visual Reasoning diagnostics dataset, is a synthetic dataset for visual question answering: 100,000 images of rendered scenes, each a collection of three to ten simple 3D objects, and 999,968 automatically generated questions about them, of which 853,554 are unique ([[johnson2017clevr]], Section 3 and Figure 3). An object is a cube, a sphere or a cylinder, with one of two sizes, one of two materials and one of eight colours; a question asks about the objects' attributes, counts, comparisons, existence or spatial and same-attribute relations, and is represented as a functional program that is executed on the scene graph to give the answer ([[johnson2017clevr]], Section 3 and Appendix A). The images are split into 70,000 for training, 15,000 for validation and 15,000 for test, with 699,989, 149,991 and 149,988 questions respectively ([[johnson2017clevr]], Figure 3).

```quote
In this paper we propose a diagnostic dataset for studying the ability of VQA systems to perform visual reasoning. We refer to this dataset as the Compositional Language and Elementary Visual Reasoning diagnostics dataset (CLEVR; pronounced as clever in homage to Hans). CLEVR contains 100k rendered images and about one million automatically-generated questions, of which 853k are unique. It has challenging images and questions that test visual reasoning abilities such as counting, comparing, logical reasoning, and storing information in memory, as illustrated in Figure 1.
```

## Remarks

- `examples` counts the images; the dataset holds 999,968 questions about them, 853,554 of them unique (Figure 3). The questions are generated from 90 question families, each with a program template and on average four text templates (Section 3).
- CLEVR is not a classification dataset, so `classes` is empty: the answer to a question is whatever its program returns, yes or no, an integer between zero and ten, or an attribute value, one of eight colours, two sizes, two materials or three shapes (Appendix A), and the paper gives no number of classes.
- The paper does not state the pixel size of the images, so `input-size` is empty; it says only that scenes are rendered with Blender, with the lights and camera jittered in each image (Section 3).
- The scenes are sampled so that no objects intersect and every object is at least partially visible, and the questions are sampled to reduce question-conditional bias (Section 3).
- The paper introduces CLEVR as a diagnostic dataset and stresses that accuracy on it is not an end in itself: a system with explicit knowledge of the CLEVR universe might score well without generalizing to real-world settings, so CLEVR is meant to be used with other VQA datasets (Section 1).
