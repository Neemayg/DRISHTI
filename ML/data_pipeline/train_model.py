import os
import pandas as pd
import numpy as np
from sklearn.model_selection import train_test_split
from sklearn.metrics import classification_report, accuracy_score
from sklearn.utils.class_weight import compute_class_weight
from sklearn.preprocessing import LabelEncoder
import xgboost as xgb
import lightgbm as lgb
from catboost import CatBoostClassifier
import joblib
import warnings
warnings.filterwarnings('ignore')

print("Starting DRISHTI Phase 3: State-of-the-Art (SOTA) Training...")

base_path = r"c:\Users\krish\Desktop\Datasets\ML"
data_path = os.path.join(base_path, 'data_pipeline', 'DRISHTI_Unified_Training_Data_SOTA.parquet')

# 1. Load Data
print(f"Loading unified SOTA dataset from {data_path}...")
df = pd.read_parquet(data_path)

# 2. Preprocessing
print("Preprocessing features...")
df = pd.get_dummies(df, columns=['protocol'], drop_first=False)

feature_cols = [c for c in df.columns if c not in ['label_binary', 'label_multi']]
X = df[feature_cols]

le = LabelEncoder()
y_multi = le.fit_transform(df['label_multi'])
class_names = le.classes_

# Compute Class Weights to heavily penalize minority class errors
print("Computing Class Weights...")
weights = compute_class_weight(class_weight='balanced', classes=np.unique(y_multi), y=y_multi)
class_weight_dict = dict(zip(np.unique(y_multi), weights))
sample_weights = np.array([class_weight_dict[y] for y in y_multi])

# Split data: Train (80%), Val (10% for Early Stopping), Test (10% for final evaluation)
X_temp, X_test, y_temp, y_test, w_temp, w_test = train_test_split(X, y_multi, sample_weights, test_size=0.1, random_state=42, stratify=y_multi)
X_train, X_val, y_train, y_val, w_train, w_val = train_test_split(X_temp, y_temp, w_temp, test_size=0.1111, random_state=42, stratify=y_temp)

print(f"Training set: {len(X_train)} samples")
print(f"Validation set: {len(X_val)} samples (For Early Stopping)")
print(f"Testing set: {len(X_test)} samples")

model_dir = os.path.join(base_path, 'data_pipeline', 'models')
os.makedirs(model_dir, exist_ok=True)

# 3. Model Training (Independent with Early Stopping to guarantee no overfitting)

print("\n--- Training Model 1: XGBoost ---")
xgb_model = xgb.XGBClassifier(
    n_estimators=300, 
    max_depth=10, 
    learning_rate=0.1,
    tree_method='hist',
    early_stopping_rounds=15, # Stop if validation error doesn't improve for 15 trees
    n_jobs=-1,
    random_state=42
)
xgb_model.fit(
    X_train, y_train, 
    sample_weight=w_train,
    eval_set=[(X_val, y_val)],
    verbose=False
)
print(f"XGBoost stopped at tree {xgb_model.best_iteration}")

print("\n--- Training Model 2: LightGBM ---")
# LightGBM natively supports class weights during init
lgb_model = lgb.LGBMClassifier(
    n_estimators=300,
    max_depth=12,
    learning_rate=0.1,
    class_weight='balanced',
    n_jobs=-1,
    random_state=42,
    verbose=-1
)
lgb_model.fit(
    X_train, y_train,
    eval_set=[(X_val, y_val)],
    callbacks=[lgb.early_stopping(stopping_rounds=15, verbose=False)]
)
print(f"LightGBM stopped at tree {lgb_model.best_iteration_}")

print("\n--- Training Model 3: CatBoost (The Tabular King) ---")
# CatBoost is extremely resistant to overfitting
cat_model = CatBoostClassifier(
    iterations=300,
    depth=8,
    learning_rate=0.1,
    class_weights=class_weight_dict,
    early_stopping_rounds=15,
    thread_count=-1,
    random_seed=42,
    verbose=False
)
cat_model.fit(
    X_train, y_train,
    eval_set=(X_val, y_val)
)
print(f"CatBoost stopped at tree {cat_model.get_best_iteration()}")

# 4. Custom Soft Voting Inference on Test Set
print("\n--- Evaluating Phase 3 SOTA Ensemble Model ---")
p1 = xgb_model.predict_proba(X_test)
p2 = lgb_model.predict_proba(X_test)
p3 = cat_model.predict_proba(X_test)

# Average the probabilities
ensemble_proba = (p1 + p2 + p3) / 3.0

# 5. Security Thresholding Evaluation (Flag anything malicious if proba > 0.3)
y_pred_sota = []
normal_idx = list(class_names).index('Normal')

for prob in ensemble_proba:
    # If the combined probability of ALL malicious classes is > 30%
    malicious_prob = np.sum(prob) - prob[normal_idx]
    if malicious_prob > 0.30:
        # It's an attack. Find the specific attack with the highest prob among malicious classes.
        prob_copy = prob.copy()
        prob_copy[normal_idx] = -1 # Ignore 'Normal'
        y_pred_sota.append(np.argmax(prob_copy))
    else:
        # Safe
        y_pred_sota.append(normal_idx)

y_pred_sota = np.array(y_pred_sota)

print(f"Accuracy: {accuracy_score(y_test, y_pred_sota):.5f}")
print("\nClassification Report (With Custom Security Thresholds):")
print(classification_report(y_test, y_pred_sota, target_names=class_names))

# 6. Save Artifacts
print("\nSaving SOTA model artifacts...")
joblib.dump(xgb_model, os.path.join(model_dir, 'drishti_xgb_sota.pkl'))
joblib.dump(lgb_model, os.path.join(model_dir, 'drishti_lgb_sota.pkl'))
joblib.dump(cat_model, os.path.join(model_dir, 'drishti_cat_sota.pkl'))

joblib.dump(list(X.columns), os.path.join(model_dir, 'feature_names.pkl'))
joblib.dump(le, os.path.join(model_dir, 'label_encoder.pkl'))

print("Phase 3 Complete! State-of-the-Art Model saved successfully.")
