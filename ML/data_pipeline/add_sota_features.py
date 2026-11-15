import os
import pandas as pd
import numpy as np

base_path = r"c:\Users\krish\Desktop\Datasets\ML"
input_path = os.path.join(base_path, 'data_pipeline', 'DRISHTI_Unified_Training_Data_PROD.parquet')
output_path = os.path.join(base_path, 'data_pipeline', 'DRISHTI_Unified_Training_Data_SOTA.parquet')

print(f"Loading PROD dataset from {input_path}...")
df = pd.read_parquet(input_path)

print("Calculating Derived SOTA Features...")
# Prevent division by zero
epsilon = 1e-6

df['bytes_per_packet_src'] = df['src_bytes'] / (df['src_pkts'] + epsilon)
df['bytes_per_packet_dst'] = df['dst_bytes'] / (df['dst_pkts'] + epsilon)

df['bytes_per_sec'] = (df['src_bytes'] + df['dst_bytes']) / (df['duration_sec'] + epsilon)
df['pkts_per_sec'] = (df['src_pkts'] + df['dst_pkts']) / (df['duration_sec'] + epsilon)

df['byte_ratio'] = df['src_bytes'] / (df['dst_bytes'] + epsilon)

# Replace infinities just in case
df.replace([np.inf, -np.inf], 0, inplace=True)

print(f"Saving SOTA dataset to {output_path}...")
df.to_parquet(output_path, index=False)

print(f"Successfully added SOTA features to {len(df)} rows!")
print("New Features:", ['bytes_per_packet_src', 'bytes_per_packet_dst', 'bytes_per_sec', 'pkts_per_sec', 'byte_ratio'])
