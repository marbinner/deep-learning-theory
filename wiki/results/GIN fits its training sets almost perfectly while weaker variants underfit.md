---
type: result
summary: On nine graph classification benchmarks GIN fits its training sets almost perfectly while mean- and max-aggregating variants and 1-layer-perceptron variants underfit, as the theory of representational power predicts.
rigor: empirical
provenance: published
source: "[[xu2018how]]"
locator: "Section 7.1, Figure 4 and Table 1"
assumes: ["[[Message-passing GNN]]"]
unreported: [data, target, initialization, objective, algorithm]
architectures: ["[[Graph neural networks]]"]
review: draft
---

On the nine graph classification benchmarks of the source (four bioinformatics, five social networks), the GNN variants of [[Message-passing GNN|message passing]] were trained and evaluated under one protocol: 10-fold cross-validation with an SVM classifier, 5 GNN layers, 2-layer MLPs, batch normalization, Adam with initial learning rate $0.01$. GIN (sum aggregator with MLP update) fits every training set almost perfectly; the variants that replace the sum with mean or max pooling, or the MLP with a 1-layer perceptron, severely underfit on many datasets. The training accuracies rank the models as the theory ranks their representational power — MLP updates above 1-layer perceptrons, sum above mean and max — and no GNN's training accuracy exceeds that of the WL subtree kernel, as the upper bound of [[Any aggregation-based GNN is no more powerful than the Weisfeiler-Lehman test]] predicts. On the two Reddit datasets, where every node carries the same feature, the mean-aggregating variants reach $50.0 \pm 0.0$ and $20.0 \pm 0.0$ percent, chance level.

## Method

The source reports this in its Section 7.1, Figure 4 (training curves) and Table 1 (test accuracies). Training accuracies were measured with hyper-parameters fixed across the datasets: 5 GNN layers, 64 hidden units, minibatch 128, dropout 0.5; the WL subtree kernel baseline used 4 iterations, comparable to the 5 layers. Test accuracies come from 10-fold cross-validation with LIB-SVM, tuning hidden units, batch size, dropout and the number of epochs per dataset. The mean aggregator on REDDIT-BINARY and REDDIT-MULTI5K gives $50.0 \pm 0.0$ and $20.0 \pm 0.0$ percent (Table 1, rows Mean–MLP and Mean–1-Layer), which is chance for two and five classes.

## Remarks

The finding is an observation on these nine datasets at these sizes, not a theorem: it says the models as trained behaved as the theory predicts, not that training finds the most expressive function. The source itself notes that its theoretical results "do not directly speak about the generalization ability of GNNs", and that GIN-0 generalized slightly better than GIN-`ε` despite fitting the training data equally well. The social datasets carry no informative node features by construction, which is what makes the mean aggregator's failure there visible; on the bioinformatics datasets, where features are categorical and informative, the gaps between variants are smaller.
