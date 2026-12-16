---
type: result
summary: On nine graph classification benchmarks GIN fits its training sets almost perfectly while mean- and max-aggregating variants and 1-layer-perceptron variants underfit, as the theory of representational power predicts.
rigor: empirical
provenance: published
source: "[[xu2018how]]"
locator: "Section 7.1, Figure 4 and Table 1"
assumes: ["[[Message-passing GNN]]", "[[Nine graph classification benchmarks]]", "[[Graph classification task]]", "[[GIN graph classification experiment protocol]]"]
unreported: [initialization, objective]
architectures: ["[[Graph neural networks]]"]
review: draft
---

On the nine graph classification benchmarks of the source (four bioinformatics, five social networks), the GNN variants of [[Message-passing GNN|message passing]] were trained and evaluated under one protocol: 10-fold cross-validation with an SVM classifier, 5 GNN layers, 2-layer MLPs, batch normalization, Adam with initial learning rate $0.01$; all models used sum readout on the bioinformatics datasets and mean readout on the social datasets, and max-pooling was not run on REDDIT-BINARY, REDDIT-MULTI5K and COLLAB. GIN (sum aggregator with MLP update) fits every training set almost perfectly; the variants that replace the sum with mean or max pooling, or the MLP with a 1-layer perceptron, severely underfit on many datasets. The training accuracy patterns align with the ranking by representational power — GNN variants with MLPs tend to have higher training accuracies than those with 1-layer perceptrons, and sum aggregators tend to fit the training sets better than mean and max-pooling aggregators — and no GNN's training accuracy exceeds that of the WL subtree kernel, as the upper bound of [[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]] predicts. On the two Reddit datasets, where every node carries the same feature, the mean-aggregating variants reach $50.0 \pm 0.0$ and $20.0 \pm 0.0$ percent, chance level.

```quote
First, both the theoretically most powerful GNN, i.e. GIN-$\epsilon$ and GIN-0, are able to almost perfectly fit all the training sets. [...] In comparison, the GNN variants using mean/max pooling or 1-layer perceptrons severely underfit on many datasets. In particular, the training accuracy patterns align with our ranking by the models’ representational power: GNN variants with MLPs tend to have higher training accuracies than those with 1-layer perceptrons, and GNNs with sum aggregators tend to fit the training sets better than those with mean and max-pooling aggregators. [...] On our datasets, training accuracies of the GNNs never exceed those of the WL subtree kernel. This is expected because GNNs generally have lower discriminative power than the WL test. [...] For the Reddit datasets, all nodes share the same scalar as node feature. [...] Mean-aggregation GNNs, however, fail to capture any structures of the unlabeled graphs (as predicted in Section 5.2) and do not perform better than random guessing.
```

## Method

The source reports this in its Section 7.1, Figure 4 (training curves) and Table 1 (test accuracies). Training accuracies were measured with hyper-parameters fixed across the datasets: 5 GNN layers, 64 hidden units, minibatch 128, dropout 0.5; the WL subtree kernel baseline used 4 iterations, comparable to the 5 layers. Test accuracies come from 10-fold cross-validation with LIB-SVM, tuning hidden units, batch size, dropout and the number of epochs per dataset. The mean aggregator on REDDIT-BINARY and REDDIT-MULTI5K gives $50.0 \pm 0.0$ and $20.0 \pm 0.0$ percent (Table 1, rows Mean–MLP and Mean–1-Layer), which is chance for two and five classes.

## Remarks

The finding is an observation on these nine datasets at these sizes, not a theorem: it says the models as trained behaved as the theory predicts, not that training finds the most expressive function. The source itself notes that its theoretical results "do not directly speak about the generalization ability of GNNs", and that GIN-0 generalized slightly better than GIN-`ε` despite fitting the training data equally well. For the Reddit datasets, all node feature vectors are the same (uninformative) by construction, which is what makes the mean aggregator's failure there visible; the bioinformatics graphs instead have categorical input features, and the other social graphs use one-hot encodings of node degrees.
