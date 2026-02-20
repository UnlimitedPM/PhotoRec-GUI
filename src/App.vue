<template>
  <main class="container">
    <header>
      <h1>Data Rescue GUI</h1>
      <p class="subtitle">Interface graphique propulsée par PhotoRec</p>
    </header>

    <section class="config-panel" v-if="!isScanning">
      <div class="form-group">
        <label>Disque à analyser :</label>
        <select v-model="selectedDrive">
          <option v-for="disk in disks" :key="disk.mount_point" :value="disk.mount_point">
            {{ disk.name }} ({{ disk.mount_point }}) - {{ (disk.total_space / 1e9).toFixed(2) }} Go
          </option>
        </select>
      </div>

      <div class="form-group">
        <label>Dossier de sauvegarde :</label>
        <input type="text" v-model="targetDir" placeholder="Ex: C:\Users\Public\Downloads\testrecup" />
      </div>

      <div class="form-group mode-selector">
        <label>Mode d'analyse :</label>
        <div class="radio-group">
          <label class="radio-btn">
            <input type="radio" v-model="scanMode" value="default" /> 
            🚀 Classique (Windows, Images, Vidéos, Docs)
          </label>
          <label class="radio-btn">
            <input type="radio" v-model="scanMode" value="custom" /> 
            ⚙️ Personnalisé (Avancé)
          </label>
        </div>
      </div>

      <div class="advanced-settings" v-if="scanMode === 'custom'">
        <h3>Paramètres d'Analyse</h3>
        
        <div class="form-group">
          <label>Système de Fichiers cible :</label>
          <select v-model="isExtFs">
            <option :value="false">Windows / Mac (NTFS, FAT32, exFAT, HFS+)</option>
            <option :value="true">Linux (Ext2, Ext3, Ext4)</option>
          </select>
        </div>

        <div class="form-group">
          <label>Fichiers à récupérer :</label>
          <div class="checkbox-grid">
            <label><input type="checkbox" value="jpg" v-model="selectedExtensions"> Images JPG</label>
            <label><input type="checkbox" value="png" v-model="selectedExtensions"> Images PNG</label>
            <label><input type="checkbox" value="mov" v-model="selectedExtensions"> Vidéos (MP4/MOV)</label>
            <label><input type="checkbox" value="pdf" v-model="selectedExtensions"> Documents PDF</label>
            <label><input type="checkbox" value="doc" v-model="selectedExtensions"> Word/Excel anciens</label>
            <label><input type="checkbox" value="zip" v-model="selectedExtensions"> ZIP & Office modernes</label>
            <label><input type="checkbox" value="txt" v-model="selectedExtensions"> Fichiers Textes</label>
            <label><input type="checkbox" value="mp3" v-model="selectedExtensions"> Musique MP3</label>
          </div>
        </div>
      </div>

      <button class="btn-primary" @click="startRecovery" :disabled="!selectedDrive || !targetDir">
        Démarrer la Récupération
      </button>
    </section>

    <section class="progress-panel" v-else>
      <h2>{{ scanProgress === 100 ? 'Récupération terminée !' : 'Analyse en cours...' }}</h2>
      <div class="progress-bar-bg">
        <div class="progress-bar-fill" :style="{ width: scanProgress + '%' }"></div>
      </div>
      
      <div class="stats">
        <p class="status-text">{{ currentStatus }}</p>
        <p class="files-count">📁 {{ filesRecovered }} Fichiers récupérés</p>
      </div>

      <div class="action-buttons">
        <button class="btn-danger" @click="stopRecovery" v-if="scanProgress < 100">
          Arrêter l'analyse
        </button>
        
        <template v-else>
          <button class="btn-success" @click="openFolder">📂 Ouvrir le dossier</button>
          <button class="btn-secondary" @click="resetApp">🔙 Nouvelle analyse</button>
        </template>
      </div>
    </section>
  </main>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

interface DiskInfo {
  name: string;
  mount_point: string;
  total_space: number;
  available_space: number;
  is_removable: boolean;
}

const disks = ref<DiskInfo[]>([]);
const selectedDrive = ref("");

// --- NOUVEAU : Mémoire du navigateur ---
// Récupère le dernier dossier utilisé, sinon met une valeur par défaut
const targetDir = ref(localStorage.getItem("photorec_targetDir") || "C:\\Users\\Public\\Downloads\\testrecup");

// Sauvegarde automatiquement le chemin dans le navigateur à chaque fois que tu le modifies !
watch(targetDir, (newVal) => {
  localStorage.setItem("photorec_targetDir", newVal);
});

const scanMode = ref("default"); // 'default' ou 'custom'
const isExtFs = ref(false); 
const selectedExtensions = ref(['jpg', 'png', 'mov', 'pdf', 'doc', 'zip', 'txt', 'mp3']);

const isScanning = ref(false);
const scanProgress = ref(0);
const filesRecovered = ref(0);
const currentStatus = ref("Prêt à scanner");

async function refreshDisks() {
  try {
    disks.value = await invoke("get_disks");
    if (disks.value.length > 0) {
      selectedDrive.value = disks.value[0].mount_point;
    }
  } catch (error) {
    console.error("Erreur disques:", error);
  }
}

async function startRecovery() {
  if (!selectedDrive.value || !targetDir.value) return;

  // L'ASTUCE DES MODES : On définit ce qu'on envoie à Rust
  let finalExts = selectedExtensions.value;
  let finalIsExt = isExtFs.value;

  if (scanMode.value === "default") {
    // En mode par défaut, on force les extensions classiques et Windows (sans modifier les cases à cocher visuelles de l'utilisateur)
    finalExts = ['jpg', 'png', 'mov', 'pdf', 'doc', 'zip', 'txt', 'mp3'];
    finalIsExt = false;
  } else if (finalExts.length === 0) {
    alert("Veuillez sélectionner au moins un type de fichier !");
    return;
  }

  isScanning.value = true;
  scanProgress.value = 0;
  filesRecovered.value = 0;
  currentStatus.value = "Initialisation du scan...";

  try {
    await invoke("run_photorec", { 
      drive: selectedDrive.value, 
      targetDir: targetDir.value,
      isExt: finalIsExt,
      extensions: finalExts
    });
  } catch (error) {
    currentStatus.value = "Erreur : " + error;
    isScanning.value = false;
  }
}

async function stopRecovery() {
  currentStatus.value = "Arrêt... Déverrouillage des fichiers...";
  await invoke("stop_photorec");
}

// NOUVEAU : Ouvre l'explorateur Windows
async function openFolder() {
  try {
    await invoke("open_folder", { path: targetDir.value });
  } catch (error) {
    console.error("Impossible d'ouvrir le dossier", error);
  }
}

// NOUVEAU : Réinitialise l'UI pour un nouveau scan
function resetApp() {
  isScanning.value = false;
  scanProgress.value = 0;
  filesRecovered.value = 0;
  currentStatus.value = "Prêt à scanner";
}

onMounted(async () => {
  await refreshDisks();

  await listen<{ percentage: number; files: number; eta: string }>('photorec-progress', (event) => {
    scanProgress.value = event.payload.percentage;
    filesRecovered.value = event.payload.files;
    currentStatus.value = `Temps restant : ${event.payload.eta}`;
  });

  await listen('photorec-done', () => {
    scanProgress.value = 100;
    currentStatus.value = "Opération terminée avec succès.";
  });
});
</script>

<style scoped>
.container { max-width: 600px; margin: 0 auto; padding: 2rem; font-family: sans-serif; }
.form-group { margin-bottom: 1.5rem; }
.form-group label { display: block; font-weight: bold; margin-bottom: 0.5rem; }
select, input[type="text"] { width: 100%; padding: 0.8rem; border-radius: 4px; border: 1px solid #ccc; font-size: 1rem; }

/* Styles du sélecteur de mode */
.mode-selector .radio-group { display: flex; flex-direction: column; gap: 0.5rem; background: #f0f4f8; padding: 1rem; border-radius: 6px; border: 1px solid #d9e2ec; }
.radio-btn { display: flex; align-items: center; gap: 0.5rem; font-weight: normal; cursor: pointer; }

.advanced-settings { background: #fff; padding: 1.5rem; border-radius: 8px; margin-bottom: 1.5rem; border: 2px dashed #ccc; }
.advanced-settings h3 { margin-top: 0; font-size: 1.1rem; color: #333; margin-bottom: 1rem;}
.checkbox-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0.8rem; }

.progress-bar-bg { width: 100%; height: 25px; background: #eee; border-radius: 12px; overflow: hidden; margin: 1.5rem 0; box-shadow: inset 0 1px 3px rgba(0,0,0,0.1); }
.progress-bar-fill { height: 100%; background: linear-gradient(90deg, #4CAF50, #45a049); transition: width 0.3s ease; }

.btn-primary, .btn-danger, .btn-success, .btn-secondary { color: white; padding: 1rem; border: none; border-radius: 6px; cursor: pointer; font-size: 1rem; font-weight: bold; width: 100%; }
.btn-primary { background: #007bff; }
.btn-primary:disabled { background: #ccc; cursor: not-allowed; }
.btn-danger { background: #dc3545; }
.btn-success { background: #28a745; }
.btn-secondary { background: #6c757d; }

.action-buttons { display: flex; flex-direction: column; gap: 0.8rem; margin-top: 1.5rem; }
.stats { text-align: center; margin: 1.5rem 0; background: #f8f9fa; padding: 1rem; border-radius: 8px; }
.status-text { font-style: italic; color: #555; margin-bottom: 0.5rem; }
.files-count { font-weight: bold; font-size: 1.4rem; color: #222; margin: 0; }
</style>