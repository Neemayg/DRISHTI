import os
import pandas as pd
import glob
import gc
import traceback

print("Starting Production Data Unification Pipeline...")

base_path = r"c:\Users\krish\Desktop\Datasets\ML"

unified_dfs = []
ROWS_PER_FILE = 100000 # Sample up to 100k rows from every single file to build a massive, balanced dataset without OOM.

def map_protocol(p):
    p = str(p).lower().strip()
    if p in ['tcp', '6']: return 'tcp'
    if p in ['udp', '17']: return 'udp'
    if p in ['icmp', '1']: return 'icmp'
    return 'other'

def standardize_label(lbl):
    lbl = str(lbl).lower()
    if 'normal' in lbl or 'benign' in lbl: return 'Normal'
    if 'dos' in lbl or 'syn' in lbl or 'udp' in lbl or 'netbios' in lbl or 'ldap' in lbl: return 'DoS/DDoS'
    if 'portscan' in lbl or 'recon' in lbl: return 'Reconnaissance'
    if 'bot' in lbl or 'backdoor' in lbl: return 'Botnet/Backdoor'
    if 'exploit' in lbl or 'web' in lbl or 'injection' in lbl: return 'Exploitation'
    return 'Other'

def process_file(file_path, dataset_num):
    try:
        if file_path.endswith('.csv'):
            if dataset_num == 5:
                # Dataset 5 has no headers in the data files
                df = pd.read_csv(file_path, nrows=ROWS_PER_FILE, header=None, low_memory=False)
                # Assign dummy names based on known schema, we just need specific indices
                # 3: proto, 13: dur, 27: sbytes, 28: dbytes, 25: spkts, 26: dpkts, 32: attack
                mapped_df = pd.DataFrame()
                mapped_df['protocol'] = df[3].apply(map_protocol)
                mapped_df['duration_sec'] = pd.to_numeric(df[13], errors='coerce')
                mapped_df['src_bytes'] = pd.to_numeric(df[27], errors='coerce')
                mapped_df['dst_bytes'] = pd.to_numeric(df[28], errors='coerce')
                mapped_df['src_pkts'] = pd.to_numeric(df[25], errors='coerce')
                mapped_df['dst_pkts'] = pd.to_numeric(df[26], errors='coerce')
                mapped_df['label_binary'] = df[32].apply(lambda x: 0 if standardize_label(x) == 'Normal' else 1)
                mapped_df['label_multi'] = df[32].apply(standardize_label)
                return mapped_df
            else:
                df = pd.read_csv(file_path, nrows=ROWS_PER_FILE, skipinitialspace=True, low_memory=False)
        else:
            df = pd.read_parquet(file_path)
            if len(df) > ROWS_PER_FILE:
                df = df.sample(n=ROWS_PER_FILE, random_state=42)
                
        mapped_df = pd.DataFrame()
        
        if dataset_num == 1:
            mapped_df['protocol'] = 'tcp'
            mapped_df['duration_sec'] = df['Flow Duration'] / 1e6
            mapped_df['src_bytes'] = df['Total Length of Fwd Packets']
            mapped_df['dst_bytes'] = df['Total Length of Bwd Packets']
            mapped_df['src_pkts'] = df['Total Fwd Packets']
            mapped_df['dst_pkts'] = df['Total Backward Packets']
            mapped_df['label_multi'] = df['Label'].apply(standardize_label)
            
        elif dataset_num == 2:
            mapped_df['protocol'] = df['proto'].apply(map_protocol)
            mapped_df['duration_sec'] = df['dur']
            mapped_df['src_bytes'] = df['sbytes']
            mapped_df['dst_bytes'] = df['dbytes']
            mapped_df['src_pkts'] = df['spkts']
            mapped_df['dst_pkts'] = df['dpkts']
            mapped_df['label_multi'] = df['attack_cat'].apply(standardize_label)
            
        elif dataset_num == 3:
            mapped_df['protocol'] = df['proto'].apply(map_protocol)
            mapped_df['duration_sec'] = df['duration']
            mapped_df['src_bytes'] = df['src_bytes']
            mapped_df['dst_bytes'] = df['dst_bytes']
            mapped_df['src_pkts'] = df['src_pkts']
            mapped_df['dst_pkts'] = df['dst_pkts']
            mapped_df['label_multi'] = df['type'].apply(standardize_label)
            
        elif dataset_num == 4:
            mapped_df['protocol'] = df['Protocol'].apply(map_protocol) if 'Protocol' in df.columns else 'other'
            mapped_df['duration_sec'] = df['Flow Duration'] / 1e6
            mapped_df['src_bytes'] = df['Fwd Packets Length Total']
            mapped_df['dst_bytes'] = df['Bwd Packets Length Total']
            mapped_df['src_pkts'] = df['Total Fwd Packets']
            mapped_df['dst_pkts'] = df['Total Backward Packets']
            mapped_df['label_multi'] = df['Label'].apply(standardize_label)
            
        mapped_df['label_binary'] = mapped_df['label_multi'].apply(lambda x: 0 if x == 'Normal' else 1)
        return mapped_df
    except Exception as e:
        print(f"Error processing {file_path}: {e}")
        return None

# Process all datasets
for d_num in range(1, 6):
    folder = os.path.join(base_path, f'Dataset{d_num}')
    files = glob.glob(os.path.join(folder, '*.csv')) + glob.glob(os.path.join(folder, '*.parquet'))
    print(f"\nProcessing Dataset {d_num} ({len(files)} files found)...")
    for f in files:
        if 'data_names.csv' in f: continue
        print(f"  -> {os.path.basename(f)}")
        df_mapped = process_file(f, d_num)
        if df_mapped is not None and not df_mapped.empty:
            unified_dfs.append(df_mapped)

print("\nConcatenating massive unified dataset...")
final_df = pd.concat(unified_dfs, ignore_index=True)
del unified_dfs
gc.collect()

print("Handling Missing Values...")
num_cols = final_df.select_dtypes(include=['number']).columns
str_cols = final_df.select_dtypes(include=['object', 'string']).columns
final_df[num_cols] = final_df[num_cols].fillna(-1)
final_df[str_cols] = final_df[str_cols].fillna('Unknown')

output_path = os.path.join(base_path, 'data_pipeline', 'DRISHTI_Unified_Training_Data_PROD.parquet')
print(f"Saving {len(final_df)} rows to Parquet...")
final_df.to_parquet(output_path, index=False)

print(f"\nPRODUCTION Dataset Created Successfully!")
print(f"Total Rows: {len(final_df)}")
print(f"Saved to: {output_path}")
print("\nFinal Class Distribution:")
print(final_df['label_multi'].value_counts())
