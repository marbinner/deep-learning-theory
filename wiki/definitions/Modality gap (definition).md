---
type: definition
kind: quantity
summary: "The difference between the mean of the L2-normalized embeddings of one modality and the mean of those of another in a shared representation space."
source: "[[liang2022mind]]"
locator: "Section 4.2"
review: draft
---

For a set of $n$ paired examples, let $a_i$ be the L2-normalized embedding of the $i$-th image and $c_i$ that of the $i$-th text, and let $\mu_{\mathrm{img}} = \frac{1}{n}\sum_{i=1}^{n} a_i$ and $\mu_{\mathrm{txt}} = \frac{1}{n}\sum_{i=1}^{n} c_i$ be their means. The **modality gap** is the vector

$$\Delta_{\mathrm{gap}} = \mu_{\mathrm{img}} - \mu_{\mathrm{txt}} ,$$

and the gap distance is its Euclidean norm $\lVert \Delta_{\mathrm{gap}} \rVert$. In the embedding-shift experiment of Section 4.2 of the source, where the two embeddings are L2-normalized, the gap distance of CLIP on 5,000 MSCOCO Caption validation pairs is $0.82$.

```quote
We first define the modality gap as the difference between the center of image embeddings and text embeddings:

$$\small\vec{\Delta}_{\text{gap}}=\frac{1}{n}\sum_{i=1}^{n}\textbf{x}_{i}-\frac{1}{n}\sum_{i=1}^{n}\textbf{y}_{i}$$

where $\textbf{x}_{i}$ and $\textbf{y}_{i}$ are the L2-normalized image embedding and text embedding.
```

> [!notation]
> - $a_i$ — the L2-normalized embedding of the $i$-th image.
> - $c_i$ — the L2-normalized embedding of the $i$-th text.
> - $\mu_{\mathrm{img}}$ — the mean of the L2-normalized image embeddings, $\mu_{\mathrm{img}} = \frac{1}{n}\sum_{i=1}^{n} a_i$.
> - $\mu_{\mathrm{txt}}$ — the mean of the L2-normalized text embeddings, $\mu_{\mathrm{txt}} = \frac{1}{n}\sum_{i=1}^{n} c_i$.
> - $\Delta_{\mathrm{gap}}$ — the modality gap vector, $\mu_{\mathrm{img}} - \mu_{\mathrm{txt}}$.

## Remarks

- The source writes the image embedding as `x_i` and the text embedding as `y_i`, and the gap vector with an arrow as `\vec{\Delta}_{\text{gap}}`. This wiki reserves $x$ for an input and $y$ for a label, so the note writes $a_i$ and $c_i$ for the two embeddings and $\Delta_{\mathrm{gap}}$ for the gap vector.
- The source defines the gap as the difference of the two centers and measures its norm in the embedding-shift experiment; it calls the norm the gap distance. The two modalities in the experiments are images and text.
- In the source's notation the number of pairs is $n$; the wiki uses $n$ for the number of examples in a sample, which here are the image-caption pairs.
