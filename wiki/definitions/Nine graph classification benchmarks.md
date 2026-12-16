---
type: definition
kind: object
summary: "The nine graph classification benchmarks of Xu et al. 2019: four bioinformatics datasets and five social network datasets, with the source's node features."
axis: data
source: "[[xu2018how]]"
locator: "Section 7"
review: draft
---

The data are the nine graph classification benchmarks of the source: four bioinformatics datasets (MUTAG, PTC, NCI1 and PROTEINS) and five social network datasets (COLLAB, IMDB-BINARY, IMDB-MULTI, REDDIT-BINARY and REDDIT-MULTI5K). Nodes in the bioinformatics graphs have categorical input features. Social graphs have no node features: for REDDIT-BINARY and REDDIT-MULTI5K all node feature vectors are the same, and for the other social graphs they are one-hot encodings of node degrees.

```quote
Datasets. We use 9 graph classification benchmarks: 4 bioinformatics datasets (MUTAG, PTC, NCI1, PROTEINS) and 5 social network datasets (COLLAB, IMDB-BINARY, IMDB-MULTI, REDDIT-BINARY and REDDIT-MULTI5K) (Yanardag & Vishwanathan, 2015). Importantly, our goal here is not to allow the models to rely on the input node features but mainly learn from the network structure. Thus, in the bioinformatic graphs, the nodes have categorical input features but in the social networks, they have no features. For social networks we create node features as follows: for the REDDIT datasets, we set all node feature vectors to be the same (thus, features here are uninformative); for the other social graphs, we use one-hot encodings of node degrees. Dataset statistics are summarized in Table 1, and more details of the data can be found in Appendix I.
```
