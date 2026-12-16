---
type: phenomenon
summary: "The embeddings of images and of text in a contrastively trained model lie in separate regions of the shared space."
home: "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> In multimodal contrastive models, embeddings from the two modalities occupy separate regions of the shared representation space, already at random initialization, and the contrastive objective preserves the separation.

**Modality gap** is the observation that the two modalities of a multimodal model are not mixed in the shared embedding space: the mean embedding of one modality lies away from the mean embedding of the other, so that the two sets of embeddings occupy different regions of the space. [[liang2022mind]] reported the phenomenon for pretrained multimodal contrastive models covering image-text, video-text, medical image-text and amino-acid sequence-text pairs, and showed that it already appears when the two encoders have random weights. The size of the gap is not merely descriptive: the same paper reports that shifting CLIP's embeddings to change the gap changes its zero-shot accuracy on several downstream tasks and its denigration bias on FairFace. The paper attributes the gap to a combination of model initialization and contrastive learning optimization, and says that differences in data distributions or encoder architectures are not the fundamental cause (Section 1).

## The phenomenon

The primary observation is that the embeddings of the two modalities lie in separate regions of the shared space. For pretrained multimodal contrastive models, this is reported across several models and modalities:

![[Modality gap appears in pretrained multimodal contrastive models across modalities]]

The gap is already present without training. On image-caption validation pairs of MSCOCO Caption, each random initialization of a two-encoder model produces a different cone, and the two modalities are separated at initialization:

![[Modality gap exists at random initialization of a two-encoder model]]

The quantity whose size is measured in the experiments is the difference between the mean embedding of the images and the mean embedding of the texts:

![[Modality gap (definition)]]

The source measures a gap distance of 0.82 for CLIP on its MSCOCO Caption validation pairs ([[liang2022mind]], Section 4.2).

## The smallest model that shows it

The paper isolates the cone effect that makes two encoders separate, and proves a statement about its smallest piece: one feedforward layer with a random weight matrix and bias and the ReLU activation. The theorem says that such a layer increases the cosine similarity of two fixed vectors that are not already too close, with high probability over the random weights and bias:

![[A random Gaussian ReLU layer increases the cosine similarity of two separated vectors with high probability]]

The source compares this one-layer statement with the empirical increase of pairwise cosine similarity as the number of layers grows ([[liang2022mind]], Section 3 and Figure 2(b)). It also reports an informal variance decomposition, whose detailed version bounds the share of an output's variance due to different random initializations below by a quantity tied to the average cosine similarity of the previous layer (the paper's Theorems 2 and 4, Section 3 and Appendix D); that result has no statement note on this page. The two-encoder structure turns the cone effect into a gap: the paper explains that the two encoders have different random initializations and therefore different cones before training (Section 2.3).

## Explanations

The proposed explanation has two parts, one for initialization and one for optimization ([[liang2022mind]], Section 1). The setting consists of two encoders and the contrastive objective over paired inputs:

![[Two-encoder multimodal model]]

![[Paired inputs from two modalities]]

![[Symmetric contrastive loss over paired modalities]]

At initialization, each encoder's representation is restricted to a narrow cone, and two encoders with different random initializations occupy different cones, as stated above ([[liang2022mind]], Section 1); the one-layer theorem proves that one random ReLU layer raises the cosine similarity of two fixed vectors under a bound on their initial cosine similarity. During optimization, the contrastive objective is reported to preserve the separation rather than close it: in the embedding-shift experiment, the observed gap of CLIP is a global minimum of the contrastive loss at its temperature, and the repulsive structure disappears as the temperature rises:

![[CLIP's observed modality gap is a global minimum of its contrastive loss landscape]]

The source also reports a simulation of six simulated image-text embedding pairs on a 3D unit sphere, two of them mismatched, in which the mismatched pairs reproduce the temperature-dependent repulsive structure and removing the mismatch makes it disappear (Section 4.3 and Appendix A); the model is a simulation rather than an analysis of trained encoders. The source sums up its explanation as the combination of model initialization and contrastive learning optimization (Abstract and Section 1).

## How robust is it?

The source reports distinct cones across ResNet, Vision Transformer and Text Transformer encoders, on ImageNet-pretrained models and with random noise inputs, and reports that the gap remains when the two encoders see the same data in the same modality ([[liang2022mind]], Sections 2.1 and 2.3, and Figures 2, 5, 7 and 13). The random-initialization report includes the qualification that the visualizations are two-dimensional UMAP or PCA projections and that the paper gives an average cosine similarity for a randomly initialized ResNet rather than a gap distance for each initialization; those qualifications are recorded in the statements above.

The optimization side is reported for CLIP on MSCOCO Caption: the loss-landscape test shifts embeddings by hand and re-normalizes them, so it measures the loss at shifted embeddings rather than the result of training. The source reports a separate fine-tuning experiment and a comparison of two models trained from scratch:

![[Fine-tuning CLIP at higher temperature reduces the modality gap monotonically]]

![[Training CLIP from scratch leaves a gap that depends on both initialization and optimization]]

The stated consequence of changing the gap is also restricted: shifting embeddings changes top-1 accuracy on five downstream tasks and denigration bias on FairFace. The source says the goal is to understand the phenomenon, not to propose a method to close the gap (Section 1).

![[Modifying the modality gap changes zero-shot accuracy across tasks]]

![[Increasing the modality gap reduces denigration bias across race groups]]

## What is not understood

The proved statement on this page concerns one layer applied once to two fixed vectors. The paper's detailed variance statement, Theorem 4, assumes a value for the trace of the conditional variance of the previous layer rather than deriving it from the data and architecture (Appendix D). The paper also says that how the gap generalizes to other multimodal architectures or to unimodal teacher-student settings is a direction for future work (Section 6).

On the optimization side, the loss-landscape test is an experiment on shifted CLIP embeddings (Section 4.2), and the role of mismatched data is studied in a simulation of six image-text embedding pairs on a 3D unit sphere, two of them mismatched (Section 4.3 and Appendix A); the source says the effect of data misalignment on the loss landscape and the gap in practice is left for future work. The source reports a different optimal direction for different tasks (Section 5.1, Table 1) and leaves more analysis of the relation between gap distance and downstream task performance to future work.

## See also

- [[Anisotropy of embeddings]], the narrow-cone geometry of representation vectors that the source calls the cone effect.
- [[Dimensional collapse]], another geometric property of contrastively trained embeddings, in which they occupy a low-dimensional subspace.
- [[Multimodal contrastive learning]], the setting in which the gap is observed.
