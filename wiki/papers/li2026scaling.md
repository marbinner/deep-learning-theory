---
type: paper
title: "Scaling Linear Mode Connectivity and Merging to Billion Parameter Pretrained Transformers"
authors: ["Tianyi Li", "Zhiqiang Shen"]
year: 2026
venue: "arXiv preprint"
arxiv: "2606.23607"
summary: "Aligns two independently pretrained transformers by learning transformations of both that keep their functions, and finds much lower loss barriers on the straight line between their weights, up to billions of parameters."
review: draft
---

## What it shows

- **Section 2.1, Equations 5 to 7**: a symmetry of a transformer in which every block reads the residual stream through an RMSNorm without parameters. Multiply every weight matrix that writes to the stream, such as the output projections of the attention and feed-forward blocks, by one positive number and one orthogonal matrix, the same in all layers, and multiply every matrix that reads the stream by the transpose of the orthogonal matrix. The stream is then multiplied by the number and the orthogonal matrix in every layer, the normalization removes the number, and the function stays the same. With the identity as the orthogonal matrix, this is a joint rescaling of all writes that changes no other weight.
- **Equations 1 to 4 and Appendix E**: a network with RMSNorm or LayerNorm layers that have gains and biases can be brought into this form exactly. The gains and biases go into the next linear layer. For LayerNorm the writes to the stream are also projected onto vectors of mean zero.
- **Sections 2.2 to 2.4**: further transformations that keep the function, which are permutations of heads and of hidden units, invertible matrices between query and key and between value and output, and a rescaling inside gated feed-forward layers.
- **Section 4**: both models learn their continuous transformations by gradient descent on the loss of the interpolated weights, with the permutations kept as weight matching finds them. For Pythia with 160 million parameters on WikiText the barrier falls from 6.28 to 0.18, against 0.39 for the earlier learned matching (Table 2). Without the common factor on the writes it is 0.23 (Table 4).

## Limits

- The equations are identities for the function that the network computes. The paper uses them to align trained models and does not study what they mean for training.
- The factor and the orthogonal matrix have to be common to all writes, since the shortcut adds them. Equation 7 holds from the first layer on, so the embedding has to be transformed too, which the text of Section 2.1 does not say.
- The two models need compatible architectures, dimensions and tokens (Appendix A). The barrier of OLMo-7B is significantly higher than that of Pythia (Section 4.4).
