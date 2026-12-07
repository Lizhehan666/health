use std::fs;
use std::path::{Path, PathBuf};

use crate::models::Patient;

pub struct DataManager {
    file_path: PathBuf,
    patients: Vec<Patient>,
}

impl DataManager {
    /// 创建数据管理器：目录/文件不存在时自动创建。
    pub fn new<P: AsRef<Path>>(file_path: P) -> Result<Self, String> {
        let file_path = file_path.as_ref().to_path_buf();
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("创建目录失败: {}", e))?;
        }
        if !file_path.exists() {
            fs::File::create(&file_path)
                .map_err(|e| format!("创建文件失败: {}", e))?;
        }
        Ok(Self { file_path, patients: Vec::new() })
    }

    /// 从文件加载数据。无效行会给出警告并跳过。
    pub fn load_data(&mut self) -> Result<(), String> {
        if !self.file_path.exists() {
            return Err(format!("数据文件不存在: {}", self.file_path.display()));
        }
        let content = fs::read_to_string(&self.file_path)
            .map_err(|e| format!("加载数据失败: {}", e))?;

        self.patients.clear();
        for (idx, line) in content.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() != 10 {
                eprintln!("警告: 第{}行字段数量不是10个，已跳过", idx + 1);
                continue;
            }

            let patient = Patient {
                patient_id: parts[0].trim().to_string(),
                name: parts[1].trim().to_string(),
                age: match parts[2].trim().parse() {
                    Ok(v) => v,
                    Err(_) => { eprintln!("警告: 第{}行年龄无效，已跳过", idx + 1); continue; }
                },
                gender: parts[3].trim().to_string(),
                height: match parts[4].trim().parse() {
                    Ok(v) => v,
                    Err(_) => { eprintln!("警告: 第{}行身高无效，已跳过", idx + 1); continue; }
                },
                weight: match parts[5].trim().parse() {
                    Ok(v) => v,
                    Err(_) => { eprintln!("警告: 第{}行体重无效，已跳过", idx + 1); continue; }
                },
                blood_pressure: parts[6].trim().to_string(),
                blood_sugar: match parts[7].trim().parse() {
                    Ok(v) => v,
                    Err(_) => { eprintln!("警告: 第{}行血糖无效，已跳过", idx + 1); continue; }
                },
                cholesterol: match parts[8].trim().parse() {
                    Ok(v) => v,
                    Err(_) => { eprintln!("警告: 第{}行胆固醇无效，已跳过", idx + 1); continue; }
                },
                check_date: parts[9].trim().to_string(),
            };

            match patient.validate() {
                Ok(_) => self.patients.push(patient),
                Err(e) => eprintln!("警告: 第{}行数据无效，已跳过: {}", idx + 1, e),
            }
        }
        Ok(())
    }

    /// 保存所有患者数据到文件。
    pub fn save_data(&self) -> Result<(), String> {
        let mut content = String::new();
        for p in &self.patients {
            content.push_str(&p.to_string());
            content.push('\n');
        }
        fs::write(&self.file_path, content)
            .map_err(|e| format!("保存数据失败: {}", e))
    }

    /// 添加患者：先验证，再检查 ID 唯一性，最后持久化。
    pub fn add_patient(&mut self, patient: Patient) -> Result<(), String> {
        patient.validate()?;
        if self.get_patient(&patient.patient_id).is_some() {
            return Err(format!("患者ID已存在: {}", patient.patient_id));
        }
        self.patients.push(patient);
        self.save_data()
    }

    pub fn get_patient(&self, patient_id: &str) -> Option<&Patient> {
        self.patients.iter().find(|p| p.patient_id == patient_id)
    }

    /// 更新患者：验证后按 ID 覆盖。
    pub fn update_patient(&mut self, patient: Patient) -> Result<(), String> {
        patient.validate()?;
        for p in self.patients.iter_mut() {
            if p.patient_id == patient.patient_id {
                *p = patient;
                return self.save_data();
            }
        }
        Err(format!("患者不存在: {}", patient.patient_id))
    }

    pub fn delete_patient(&mut self, patient_id: &str) -> Result<(), String> {
        if let Some(pos) = self.patients.iter().position(|p| p.patient_id == patient_id) {
            self.patients.remove(pos);
            self.save_data()
        } else {
            Err(format!("患者不存在: {}", patient_id))
        }
    }

    pub fn get_all_patients(&self) -> &[Patient] {
        &self.patients
    }
}