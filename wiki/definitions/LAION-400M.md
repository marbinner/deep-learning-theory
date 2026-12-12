---
type: definition
kind: object
family: dataset
summary: An open dataset of 400 million image-text pairs collected from Common Crawl and filtered by CLIP cosine similarity, released with their CLIP embeddings and kNN indices.
axis: data
source: "[[schuhmann2021laion]]"
locator: "Abstract; Sections 2, 3 and Table 1"
modality: [image, text]
task: the alt-text of a web page's IMG tag, kept as a pair with the image downloaded from its URL
examples: 4e8
synthetic: no
review: draft
---

**LAION-400M** is an open dataset of image-text pairs: 400 million pairs collected from Common Crawl and filtered by CLIP, released in a community effort because, to date, no publicly available dataset of sufficient scale for training multi-modal language-vision models from scratch existed ([[schuhmann2021laion]], Abstract). The authors parse the WAT files of Common Crawl for HTML `IMG` tags with an alt-text attribute, download the images from their URLs, and drop pairs with less than 5 characters of alt-text or less than 5 KB of image data, duplicates (a bloom filter on URL and alt-text), and pairs whose CLIP cosine similarity between image and text falls below 0.3, a threshold selected from human inspection; they also use the CLIP embeddings to filter out illegal content. The release holds 400 million pairs of image URL and metadata, 400 million pairs of CLIP image embedding and text, and kNN indices for similarity search; each metadata row holds a sample ID, the URL, the type of Creative Commons licence if applicable, an NSFW tag detected with CLIP (less than 1% of the images), the cosine similarity, and the image height and width. The images themselves are obtained with the `img2dataset` library, which downloads them from the URLs. As a proof of concept, the authors trained a DALL-E model on about 7.2 million randomly picked pairs for one epoch.

```quote
To address this issue, in a community effort we build and release for public LAION-400M, a dataset with CLIP-filtered 400 million image-text pairs, their CLIP embeddings and kNN indices that allow efficient similarity search.
```

## Remarks

- The dataset has no class labels and no fixed input size: the images are obtained with the `img2dataset` library, which downloads them from the URLs, so the image of a pair is whatever the linked page showed, and its size is whatever the page gave. `classes` and `input-size` are empty.
- The pairs are collected from the web, not generated, so `synthetic: no`.
- The alt-text is the text of a web page's `IMG` tag (Section 2.1); the source reports no measurement of its quality or of how well each pair's text describes its image, beyond the CLIP-similarity filter.
- Table 1 of the source reports the size distribution of the images: 413M unique samples, of which 26M have a height or width of at least 1024 pixels, 67M have height and width both of at least 512, and 211M have both at least 256.
- In December 2023 LAION announced a temporary takedown of the datasets over reports of illegal content, to ensure they are safe before republishing them (https://laion.ai/notes/laion-maintenance/).
- The source reports no CLIP model for the 0.3 cosine-similarity filter of this dataset; LAION-5B, a dataset of 5.85 billion pairs released after it, was filtered with OpenAI's ViT-B/32 CLIP model (and multilingual CLIP ViT-B/32 for non-English pairs) at thresholds of 0.28 for English pairs and 0.26 for others ([[LAION-5B]]).
