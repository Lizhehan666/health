use std::fs;
use std::path::{Path, PathBuf};

use chrono::Local;

use crate::models::Patient;

pub struct HealthAnalyzer {
    root_dir: PathBuf,
}

impl HealthAnalyzer {
    pub fn new<P: AsRef<Path>>(root_dir: P) -> Self {
        Self { root_dir: root_dir.as_ref().to_path_buf() }
    }

    /// 计算 BMI 与分类，结果保留 2 位小数。
    pub fn calculate_bmi(height: f64, weight: f64) -> Result<(f64, String), String> {
        if height <= 0.0 || weight <= 0.0 {
            return Err("身高和体重必须大于0".into());
        }
        let bmi = weight / ((height / 100.0).powi(2));
        let category = if bmi < 18.5 {
            "偏瘦"
        } else if bmi < 24.0 {
            "正常"
        } else if bmi < 28.0 {
            "超重"
        } else {
            "肥胖"
        };
        Ok(((bmi * 100.0).round() / 100.0, category.to_string()))
    }

    /// 血压状况分析。
    pub fn analyze_blood_pressure(bp_str: &str) -> Result<String, String> {
        let parts: Vec<&str> = bp_str.trim().split('/').collect();
        if parts.len() != 2 {
            return Err("血压格式必须为'收缩压/舒张压'".into());
        }
        let sys: i32 = parts[0].trim().parse()
            .map_err(|_| "血压格式无效".to_string())?;
        let dia: i32 = parts[1].trim().parse()
            .map_err(|_| "血压格式无效".to_string())?;

        let status = if sys < 90 || dia < 60 {
            "低血压"
        } else if sys >= 140 || dia >= 90 {
            "高血压"
        } else if sys >= 120 || dia >= 80 {
            "正常高值"
        } else {
            "正常"
        };
        Ok(status.to_string())
    }

    pub fn analyze_blood_sugar(value: f64) -> String {
        if value < 3.9 {
            "低血糖".into()
        } else if value <= 6.1 {
            "正常".into()
        } else if value < 7.0 {
            "空腹血糖受损".into()
        } else {
            "高血糖".into()
        }
    }

    pub fn analyze_cholesterol(value: f64) -> String {
        if value < 5.2 {
            "正常".into()
        } else if value < 6.2 {
            "边缘升高".into()
        } else {
            "高胆固醇".into()
        }
    }

    /// 生成报告并写入 "{patient_id}_report.txt"，返回报告文本。
    pub fn generate_health_report(&self, patient: &Patient) -> Result<String, String> {
        patient.validate()?;

        let (bmi, bmi_category) = Self::calculate_bmi(patient.height, patient.weight)?;
        let bp_status = Self::analyze_blood_pressure(&patient.blood_pressure)?;
        let sugar_status = Self::analyze_blood_sugar(patient.blood_sugar);
        let cholesterol_status = Self::analyze_cholesterol(patient.cholesterol);

        let line = "=".repeat(50);
        let dash = "-".repeat(50);
        let report = format!(
            "{line}\n患者健康报告\n{line}\n\
             患者ID: {}\n姓名: {}\n年龄: {}\n性别: {}\n\
             身高: {} cm\n体重: {} kg\n检查日期: {}\n{dash}\n\
             BMI: {} ({})\n血压: {} ({})\n血糖: {} ({})\n胆固醇: {} ({})\n\
             {dash}\n报告生成时间: {}\n",
            patient.patient_id, patient.name, patient.age, patient.gender,
            patient.height, patient.weight, patient.check_date,
            bmi, bmi_category,
            patient.blood_pressure, bp_status,
            patient.blood_sugar, sugar_status,
            patient.cholesterol, cholesterol_status,
            Local::now().format("%Y-%m-%d %H:%M:%S"),
        );

        let report_path = self.root_dir.join(format!("{}_report.txt", patient.patient_id));
        fs::write(&report_path, &report)
            .map_err(|e| format!("健康报告保存失败: {}", e))?;
        Ok(report)
    }
}