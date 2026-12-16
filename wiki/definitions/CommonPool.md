---
type: definition
kind: object
family: dataset
summary: The candidate pool of 12.8 billion image-text pairs from Common Crawl on which the filtering track of DataComp selects subsets to train on.
axis: data
source: "[[gadre2023datacomp]]"
locator: "Section 1; Section 3.2"
modality: [image, text]
examples: 12.8e9
synthetic: no
review: draft
---

**CommonPool** is the candidate pool of [[DataComp]]: a dataset of 12.8 billion image-text pairs collected from Common Crawl, released as an index of image URL-text pairs under a CC-BY-4.0 license, with content checks applied in its construction to remove unsafe or unwanted content ([[gadre2023datacomp]], Section 1). In the filtering track of DataComp, participants select a subset of CommonPool to train on (Section 1).

```quote
To facilitate the filtering track, our second contribution is CommonPool, a dataset of 12.8B image-text pairs collected from Common Crawl and currently the largest public image-text dataset. We release CommonPool as an index of image url-text pairs under a CC-BY-4.0 license, and apply content checks in its construction to remove unsafe or unwanted content.
```
