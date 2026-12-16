---
type: concept
summary: "What aligning the representations of two modalities learns, and why the result transfers without labels."
home: "[[Feature learning]]"
prerequisites: ["[[Contrastive learning theory]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Training one encoder per modality with a contrastive loss over matched and mismatched pairs aligns the two modalities in a shared space, so that text specifies classifiers for unseen tasks without labels, while the two modalities remain in separate narrow cones whose geometry the objective and initialization together determine.

**Multimodal contrastive learning** trains an encoder for each of two modalities, such as images and text, so that matched pairs have similar embeddings in a shared space and mismatched pairs do not. The canonical instance is [[radford2021learning|CLIP]], which trains an image encoder and a text encoder from scratch on 400 million (image, text) pairs (Section 2.2) with a symmetric cross-entropy loss over the cosine similarities of a batch (Section 2.3 of the paper). Because a shared space makes the embedding of an image close to the embedding of a text describing it, names of classes can be encoded as text and used as a classifier of images with no task labels. The loss and the zero-shot classifier have precise definitions, and there are proved statements about the geometry of the shared space under gradient flow; the two modalities do not occupy one region but remain in separate cones, the [[Modality gap]].

> [!notation]
> - $\tau$ — the temperature that scales the cosine similarities of the image-text contrastive loss and of the zero-shot classifier.
> - $\overline{\alpha}$ — the positive constant lower bound on the margin between matched and mismatched pairs.

## Intuition

The loss sees a batch of $N$ image–text pairs and asks which text goes with which image. It never asks the image encoder to reproduce the caption word by word; it only asks that the $N$ matched pairs score above the $N^2-N$ mismatched pairs. Each pair is compared against every other pair in its row and its column of the $N \times N$ similarity matrix, so a single image is pulled toward its own text and pushed away from the other $N-1$ texts, and a single text is pulled toward its own image and pushed away from the other $N-1$ images. This is the same in-batch negative structure as the [[InfoNCE loss]] of single-modality contrastive learning, with the pairing of the two modalities supplying the positive pairs in place of augmented views.

A shared embedding space makes the text encoder into a classifier generator. Once training is done, the encoder of the text side can embed the name of each class, or a prompt containing it, and the inner product of a class embedding with an image embedding measures how well the image fits the class. A softmax over these inner products, scaled by the model's temperature, is a linear classifier whose weights come from text rather than from labeled examples. The image encoder computes features and the text encoder writes the classifier's weights. This is why transfer to a new dataset requires only the names of its classes.

Geometry enters because the two encoders have different random initializations, which create different narrow cones; the gap appears even when the two encoders operate on the same data and modality (Section 2.3). Even if each pair is aligned, the images can occupy one part of the sphere and the texts another. [[liang2022mind]] finds such a separation — a modality gap — across multimodal contrastive models and even for encoders with random weights, traces it at initialization to a cone effect of deep networks and during training to the contrastive objective, and finds that the objective at a low temperature has a repulsive structure that preserves the gap. A small gap is also not automatically better: in the source's experiments, shifting the gap changes zero-shot accuracy in different directions on different datasets and changes demographic bias (Section 5 of the paper).

## The smallest model that shows it

The smallest object in which the pairing and the symmetric ranking appear is the objective on one batch. Two encoders map a batch of $N$ image–text pairs to $\ell_2$-normalized vectors in a shared space of dimension $\kappa$, and the loss is the symmetric cross-entropy over their cosine similarities.

![[Image-text contrastive loss]]

On a single batch there is no architecture to analyse and no statement about transfer: the loss depends on the embeddings only through the $N \times N$ matrix of cosine similarities, and its temperature $\tau$ sets how sharply it concentrates on the hardest mismatched pairs. The [[InfoNCE loss]] is the one-sided form of the same construction; the [[Sigmoid contrastive loss]] scores every pair of the batch independently instead of normalizing each row and column.

The smallest analytic model in this wiki of the geometry that remains after training pairs each modality with a parallel-embedding constraint and follows gradient flow on the symmetric cross-entropy loss. It is stated in the next section: it models the [[Modality gap]], not zero-shot accuracy, and there is no solvable toy model here that derives the transfer itself.

## Formal statement

The transfer procedure is defined from the trained encoders and the class names of the dataset.

![[Zero-shot image classifier from image-text similarity]]

The dynamics of the modality gap under gradient flow are the subject of the following two results of [[yaras2026explaining]]: the first assumes parallel embeddings and a positive margin between matched and mismatched pairs throughout training, and the second assumes parallel embeddings and embeddings drawn uniformly from the sphere at initialization.

![[The modality gap of a contrastive model with learnable temperature closes at most as fast as one over the log squared]]

![[At initialization, mismatched pairs enlarge the modality gap of a contrastive model]]

Together they say that the gap is not removed by gradient flow at ordinary time scales: with an exponential parameterization of the inverse temperature and a positive margin, it closes no faster than $1/\log(t)^2$, and at uniform-random initialization on the sphere mismatched pairs make it grow at the start of training. The source assumes parallel embeddings, an exponential temperature parameterization, and a sufficiently large initial inverse temperature; it notes that the parallel-embedding constraint can be broken to reduce the gap (Section 4 of [[yaras2026explaining]]).

## Evidence and limits

The central empirical claim of the transfer side is that the classifier built from text reaches supervised accuracy on a task whose labels were never seen during pretraining.

![[CLIP matches ResNet-50 zero-shot on ImageNet]]

The geometry of the space where that transfer happens is measured on pretrained encoders.

![[Multimodal contrastive models place the two modalities in separate cones]]

At CLIP's learned temperature $\tau = 1/100$, the contrastive loss has its minimum at the observed modality gap (Section 4.2 of [[liang2022mind]]).

![[The contrastive loss preserves the modality gap at low temperature]]

The distribution of concepts in the pretraining data is another limit on what transfer learns.

![[Performance on a concept grows log-linearly with its frequency in the pretraining data]]

[[udandarao2024zero]] reports that relation across 34 multimodal models and five web-crawled pretraining datasets and finds that concepts absent or rare in pretraining perform worst, which they read as exponential sample inefficiency rather than genuine zero-shot generalisation. The relation is a fit over the measured range of frequencies and the source offers no mechanism for its slope.

**Limits of the evidence.** The zero-shot result is for CLIP's best model on ImageNet with class names as text, and the source reports much weaker zero-shot performance on specialized tasks such as satellite images, tumor detection, counting and traffic-sign recognition (Section 3.1.5 of [[radford2021learning]]). The modality-gap measurements on 5,000 pairs are from a small set of encoders on MSCOCO Caption, and the loss-landscape experiment shifts existing embeddings rather than retraining. The first gradient-flow theorem assumes parallel embeddings, an exponential temperature parameterization and a positive margin $\overline{\alpha}$ that is stated mainly for analysis, and the source says the margin assumption can be relaxed in practice; neither theorem bounds zero-shot accuracy. The source that measures the loss landscape leaves the CLIP variant of that probe unnamed, and its mismatched-pair explanation is a simulation with two mismatched pairs (Sections 4.2 to 4.3 of [[liang2022mind]]).

## Relation to other ideas

- **Single-modality contrastive learning.** [[Contrastive learning theory]] studies the same in-batch softmax loss with positive pairs created by data augmentation; multimodal contrastive learning creates positives from a pairing across modalities, and its representation can be used to build a classifier from text rather than from a probe.
- **Other losses for the same pairing.** [[InfoNCE loss]] is the one-sided softmax form; the [[Sigmoid contrastive loss]] of [[zhai2023sigmoid]] treats every image–text pair of the batch as an independent binary classification and needs no global normalization over the batch.
- **Scale, noise and data curation.** [[jia2021scaling|ALIGN]] applies a dual-encoder contrastive objective to over a billion noisy image alt-text pairs with minimal filtering, and [[gadre2023datacomp|DataComp]] fixes CLIP training code and compute to compare pretraining sets and filtering methods on 38 downstream tasks.
