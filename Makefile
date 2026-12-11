all: validate
validator: cdni.yang
	yang2dsdl -t config cdni.yang
validate: validator
	yang2dsdl -s -b cdni -t config -v tests.xml
validate-blockcast: validator
	yang2dsdl -s -b cdni -t config -v blockcast-03.xml
clean:
	rm -rf cdni-config.dsrl cdni-config.rng cdni-config.sch cdni-gdefs-config.rng
