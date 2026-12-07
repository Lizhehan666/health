mod models;
mod utils;

use std::io::{self, Write};
use std::path::PathBuf;

use models::Patient;
use utils::{DataManager, HealthAnalyzer};

struct HealthSystem {
    data_manager: DataManager,
    analyzer: HealthAnalyzer,
}

impl HealthSystem {
    fn new() -> Result<Self, String> {
        // 以项目根为基准，确保数据文件和报告位置固定
        let base_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let data_file = base_dir.join("data").join("patient_records.txt");

        let data_manager = DataManager::new(&data_file)?;
        let analyzer = HealthAnalyzer::new(&base_dir);
        Ok(Self { data_manager, analyzer })
    }

    fn display_menu(&self) {
        println!("\n{}", "=".repeat(40));
        println!("患者健康记录管理系统");
        println!("{}", "=".repeat(40));
        println!("1. 查看患者信息");
        println!("2. 添加新患者");
        println!("3. 更新患者信息");
        println!("4. 删除患者");
        println!("5. 生成健康报告");
        println!("0. 退出系统");
        println!("{}", "=".repeat(40));
    }

    fn read_line(prompt: &str) -> String {
        print!("{}", prompt);
        io::stdout().flush().ok();
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) | Err(_) => {
                println!();
                std::process::exit(0);
            }
            Ok(_) => input.trim().to_string(),
        }
    }

    fn read_int(prompt: &str, min: i64, max: i64) -> i64 {
        loop {
            match Self::read_line(prompt).parse::<i64>() {
                Ok(v) if (min..=max).contains(&v) => return v,
                Ok(_) => println!("请输入{}-{}之间的整数", min, max),
                Err(_) => println!("输入无效，请输入整数"),
            }
        }
    }

    fn read_float(prompt: &str, min: f64, max: f64) -> f64 {
        loop {
            match Self::read_line(prompt).parse::<f64>() {
                Ok(v) if v >= min && v <= max => return v,
                Ok(_) => println!("请输入{}-{}之间的数字", min, max),
                Err(_) => println!("输入无效，请输入数字"),
            }
        }
    }

    fn input_patient_data(&self) -> Result<Patient, String> {
        println!("\n请输入患者信息：");
        let patient_id = Self::read_line("患者ID（以P开头）: ");
        let name = Self::read_line("姓名: ");
        let age = Self::read_int("年龄（0-120）: ", 0, 120);
        let gender = Self::read_line("性别（男/女/M/F）: ");
        let height = Self::read_float("身高cm（50-250）: ", 50.0, 250.0);
        let weight = Self::read_float("体重kg（20-200）: ", 20.0, 200.0);
        let blood_pressure = Self::read_line("血压（如120/80）: ");
        let blood_sugar = Self::read_float("血糖: ", 0.0, 50.0);
        let cholesterol = Self::read_float("胆固醇: ", 0.0, 20.0);
        let check_date = Self::read_line("检查日期（YYYY-MM-DD）: ");

        let patient = Patient::new(
            patient_id, name, age, gender, height, weight,
            blood_pressure, blood_sugar, cholesterol, check_date,
        );
        patient.validate()?;
        Ok(patient)
    }

    fn input_update_patient(&self, old: &Patient) -> Result<Patient, String> {
        println!("\n直接回车表示保留原值：");
        let prompt = |label: &str, default: &str| -> String {
            let s = Self::read_line(&format!("{}[{}]: ", label, default));
            if s.is_empty() { default.to_string() } else { s }
        };

        let patient_id = old.patient_id.clone();
        let name = prompt("姓名", &old.name);
        let age: i64 = prompt("年龄", &old.age.to_string())
            .parse().map_err(|_| "年龄必须是整数".to_string())?;
        let gender = prompt("性别", &old.gender);
        let height: f64 = prompt("身高cm", &old.height.to_string())
            .parse().map_err(|_| "身高必须是数字".to_string())?;
        let weight: f64 = prompt("体重kg", &old.weight.to_string())
            .parse().map_err(|_| "体重必须是数字".to_string())?;
        let blood_pressure = prompt("血压", &old.blood_pressure);
        let blood_sugar: f64 = prompt("血糖", &old.blood_sugar.to_string())
            .parse().map_err(|_| "血糖必须是数字".to_string())?;
        let cholesterol: f64 = prompt("胆固醇", &old.cholesterol.to_string())
            .parse().map_err(|_| "胆固醇必须是数字".to_string())?;
        let check_date = prompt("检查日期", &old.check_date);

        let patient = Patient::new(
            patient_id, name, age, gender, height, weight,
            blood_pressure, blood_sugar, cholesterol, check_date,
        );
        patient.validate()?;
        Ok(patient)
    }

    fn run(&mut self) {
        loop {
            self.display_menu();
            let choice = Self::read_line("请选择操作: ");
            let result = match choice.as_str() {
                "1" => self.handle_view(),
                "2" => self.handle_add(),
                "3" => self.handle_update(),
                "4" => self.handle_delete(),
                "5" => self.handle_report(),
                "0" => {
                    println!("感谢使用，系统退出。");
                    break;
                }
                _ => {
                    println!("无效选项，请重新选择");
                    Ok(())
                }
            };
            if let Err(e) = result {
                println!("操作失败: {}", e);
            }
        }
    }

    fn handle_view(&self) -> Result<(), String> {
        let id = Self::read_line("输入患者ID查看单个患者，直接回车查看全部: ");
        if !id.is_empty() {
            match self.data_manager.get_patient(&id) {
                Some(p) => println!("\n{}", p),
                None => println!("未找到患者: {}", id),
            }
        } else {
            let all = self.data_manager.get_all_patients();
            if all.is_empty() {
                println!("暂无患者记录");
            } else {
                for p in all {
                    println!("{}", "-".repeat(40));
                    println!("{}", p);
                }
            }
        }
        Ok(())
    }

    fn handle_add(&mut self) -> Result<(), String> {
        let patient = self.input_patient_data()?;
        let id = patient.patient_id.clone();
        self.data_manager.add_patient(patient)?;
        println!("添加成功: {}", id);
        Ok(())
    }

    fn handle_update(&mut self) -> Result<(), String> {
        let id = Self::read_line("请输入要更新的患者ID: ");
        let old = match self.data_manager.get_patient(&id) {
            Some(p) => p.clone(),
            None => {
                println!("未找到患者: {}", id);
                return Ok(());
            }
        };
        let patient = self.input_update_patient(&old)?;
        self.data_manager.update_patient(patient)?;
        println!("更新成功: {}", id);
        Ok(())
    }

    fn handle_delete(&mut self) -> Result<(), String> {
        let id = Self::read_line("请输入要删除的患者ID: ");
        let name = match self.data_manager.get_patient(&id) {
            Some(p) => p.name.clone(),
            None => {
                println!("未找到患者: {}", id);
                return Ok(());
            }
        };
        let confirm = Self::read_line(
            &format!("确认删除患者{}({})？(y/n): ", name, id),
        );
        if confirm.eq_ignore_ascii_case("y") {
            self.data_manager.delete_patient(&id)?;
            println!("删除成功");
        } else {
            println!("已取消删除");
        }
        Ok(())
    }

    fn handle_report(&self) -> Result<(), String> {
        let id = Self::read_line("请输入要生成报告的患者ID: ");
        let patient = match self.data_manager.get_patient(&id) {
            Some(p) => p.clone(),
            None => {
                println!("未找到患者: {}", id);
                return Ok(());
            }
        };
        let report = self.analyzer.generate_health_report(&patient)?;
        println!("{}", report);
        println!("报告已保存为: {}_report.txt", patient.patient_id);
        Ok(())
    }
}

fn main() {
    let mut system = match HealthSystem::new() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("初始化失败: {}", e);
            std::process::exit(1);
        }
    };

    if let Err(e) = system.data_manager.load_data() {
        eprintln!("数据加载失败: {}", e);
    }

    system.run();
}