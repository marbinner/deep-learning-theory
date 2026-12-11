---
type: definition
kind: object
family: dataset
summary: "An open dataset of 5.85 billion image-text pairs collected from Common Crawl and filtered by CLIP similarity, in an English subset, a multilingual subset and a subset whose language could not be detected."
axis: data
source: "[[schuhmann2022laion]]"
locator: "Abstract; Sections 1, 3.1 and 4"
modality: image
task: the alt-text of the web page an image came from, kept as a pair with the image
examples: 5.85e9
synthetic: no
review: draft
---

**LAION-5B** is a dataset of image-text pairs for training image-text models, released by LAION as the largest public dataset of its kind: 5.85 billion pairs collected from Common Crawl and filtered by the cosine similarity between CLIP embeddings of the image and of its text ([[schuhmann2022laion]], Abstract). It comes in three subsets: 2.32 billion English pairs (LAION-2B-en), 2.26 billion pairs from over 100 other languages, and 1.27 billion pairs whose language a detector could not identify. Each pair holds the URL of the image as downloaded from the web page it appeared on, the alt-text of the page's `IMG` tag as its text, the image's height and width, the CLIP similarity score, and scores from watermark and NSFW detectors. Filtering removed pairs with less than 5 characters of text, less than 5 KB of image data, and potentially malicious, large or redundant images, then English pairs whose CLIP ViT-B/32 similarity fell below 0.28 and other pairs below 0.26 with the multilingual CLIP ViT-B/32; this removed about 90% of the original 50 billion candidate images.

```quote
To address this problem and democratize research on large-scale multi-modal models, we present LAION-5B - a dataset consisting of 5.85 billion CLIP-filtered image-text pairs, of which 2.32B contain English language. [...] Post-Processing. After downloading the WAT files from Common Crawl, we removed data with less than 5 characters of text, less than 5 KB of image data, and potentially malicious, large, or redundant images. [...] We removed all English image-text pairs with cosine similarity below 0.28, and all other pairs with similarity below 0.26. This step removed around 90% of the original 50 billion images, leaving just short of 6 billion examples.
```

## Remarks

- The source gives the size in billions (5.85 billion, and 2.32 + 2.26 + 1.27 by subset), so `examples` is written as `5.85e9` rather than as an exact count of pairs.
- The dataset has no class labels and no fixed input size: images are released as downloads from their URLs, so the image of a pair is whatever the linked page showed. `classes` and `input-size` are empty.
- The pairs are collected, not generated, so `synthetic: no`.
- The text of a pair is the alt-text of the page the image came from, which the source notes may be search-engine-optimization spam or a keyword list rather than a description of the image (Section 6), so the text of a pair can be weakly informative.
- Filtering carries the biases of the CLIP model that did it: the source says a small-scale filter may leave pairs with weak or no semantic connection in the dataset while also removing some good ones (Section 6).
- The metadata files are Apache Parquet with one row per pair: a 64-bit identifier, the image URL, the text, the image height and width, the CLIP cosine similarity, and the NSFW and watermark scores (Section 4). The source tags 3% of the images as NSFW.
- The authors recommend the dataset for academic research use only and advise against deployed systems without investigating the behavior and biases of models trained on it (Section 1).
- In December 2023 LAION announced a temporary takedown of the datasets over reports of illegal content, to ensure they are safe before republishing them (https://laion.ai/notes/laion-maintenance/); the metadata is no longer openly downloadable from the original repositories as released.
